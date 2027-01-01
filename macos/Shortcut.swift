import AppKit
import Carbon.HIToolbox

struct TranslationKey: Codable {
    let key: UInt16
    let modifiers: UInt32
    let label: String

    init?(key: UInt16, flags: NSEvent.ModifierFlags, name: String) {
        let symbols: [(NSEvent.ModifierFlags, Int, String)] = [
            (.control, controlKey, "⌃"), (.option, optionKey, "⌥"),
            (.shift, shiftKey, "⇧"), (.command, cmdKey, "⌘"),
        ]
        guard !flags.intersection([.control, .option, .command]).isEmpty,
            Int(key) != kVK_F5, Int(key) != kVK_Escape,
            let title = Self.title(Int(key), name)
        else { return nil }
        let active = symbols.filter { flags.contains($0.0) }
        self.key = key
        modifiers = UInt32(active.reduce(0) { $0 | $1.1 })
        label = active.map { $0.2 }.joined() + title
    }

    func matches(_ other: Self) -> Bool {
        key == other.key && modifiers == other.modifiers
    }

    private static func title(_ code: Int, _ name: String) -> String? {
        let special = [
            kVK_Return: "↩", kVK_Tab: "⇥", kVK_Delete: "⌫", kVK_ForwardDelete: "⌦",
            kVK_LeftArrow: "←", kVK_RightArrow: "→", kVK_UpArrow: "↑", kVK_DownArrow: "↓",
            kVK_Space: "␣", kVK_Home: "↖", kVK_End: "↘", kVK_PageUp: "⇞", kVK_PageDown: "⇟",
            kVK_ANSI_KeypadEnter: "⌤",
        ]
        if let symbol = special[code] { return symbol }
        if name.utf16.count == 1, let value = name.utf16.first,
            (NSF1FunctionKey...NSF20FunctionKey).contains(Int(value))
        {
            return "F" + String(Int(value) - NSF1FunctionKey + 1)
        }
        guard name.count == 1, name.first?.isWhitespace == false,
            name.rangeOfCharacter(from: .controlCharacters) == nil
        else { return nil }
        return name.uppercased()
    }
}

enum ShortcutAction: String, CaseIterable {
    case selection, clipboard
    case dictationFinish = "dictation.finish"

    var storage: String { self == .dictationFinish ? "dictationFinishShortcut" : rawValue + "Shortcut" }
    var title: String {
        switch self {
        case .selection: localizedText("Translate Selected Text")
        case .clipboard: localizedText("Translate Clipboard")
        case .dictationFinish: localizedText("Insert and End Dictation")
        }
    }

    func isActive(whileDictating: Bool) -> Bool {
        self != .dictationFinish || whileDictating
    }
}

struct ShortcutBindings {
    private struct Entry {
        let key: TranslationKey
        let id: UInt32
        var pressed = false
    }
    private var entries: [ShortcutAction: Entry] = [:]
    private var generation: UInt32 = 0

    mutating func replace(
        _ action: ShortcutAction, with key: TranslationKey, reserved: [TranslationKey] = [],
        register: (UInt32) -> Bool
    ) -> Bool {
        guard !reserved.contains(where: key.matches) else { return false }
        if let match = entries.first(where: { key.matches($0.value.key) }) {
            return match.key == action
        }
        let next = generation &+ 1
        guard register(next) else { return false }
        generation = next
        entries[action] = Entry(key: key, id: next)
        return true
    }

    mutating func clear(_ action: ShortcutAction) { entries[action] = nil }

    mutating func event(_ id: UInt32, down: Bool) -> (ShortcutAction, Bool)? {
        guard let (action, entry) = entries.first(where: { $0.value.id == id }) else { return nil }
        entries[action]?.pressed = down
        return (action, down && !entry.pressed)
    }
}

@MainActor
final class Shortcut {
    static let shared = Shortcut()
    private static let signature: UInt32 = 0x5050_534C  // PPSL
    private var send: ((String) -> Void)?
    private var handler: EventHandlerRef?
    private var hotKeys: [ShortcutAction: EventHotKeyRef] = [:]
    private var bindings = ShortcutBindings()
    private var recorder: NSAlert?
    private var recording: ShortcutAction?
    private var dictationRecording = false

    var isRecording: Bool { recorder != nil }

    private func saved(_ action: ShortcutAction) -> TranslationKey? {
        guard let data = UserDefaults.standard.data(forKey: action.storage) else { return nil }
        return try? JSONDecoder().decode(TranslationKey.self, from: data)
    }

    func label(_ action: ShortcutAction) -> String {
        guard let binding = saved(action) else { return "" }
        if action.isActive(whileDictating: dictationRecording), hotKeys[action] == nil {
            return localizedText("%@ (unavailable)", binding.label)
        }
        return binding.label
    }

    func start(send: @escaping (String) -> Void) {
        self.send = send
        guard handler == nil else { return }
        var events = [kEventHotKeyPressed, kEventHotKeyReleased].map {
            EventTypeSpec(eventClass: OSType(kEventClassKeyboard), eventKind: UInt32($0))
        }
        InstallEventHandler(
            GetApplicationEventTarget(),
            { _, event, _ in
                var id = EventHotKeyID()
                guard
                    GetEventParameter(
                        event, EventParamName(kEventParamDirectObject),
                        EventParamType(typeEventHotKeyID), nil, MemoryLayout<EventHotKeyID>.size, nil, &id)
                        == noErr
                else { return OSStatus(eventNotHandledErr) }
                return MainActor.assumeIsolated {
                    Shortcut.shared.handle(id, down: GetEventKind(event) == kEventHotKeyPressed)
                }
            }, events.count, &events, nil, &handler)
        for action in ShortcutAction.allCases where action.isActive(whileDictating: dictationRecording) {
            if let key = saved(action) { _ = register(key, for: action) }
        }
    }

    func setDictationRecording(_ recording: Bool) {
        guard dictationRecording != recording else { return }
        dictationRecording = recording
        if recording {
            if let key = saved(.dictationFinish) { _ = register(key, for: .dictationFinish) }
        } else {
            // Carbon hotkeys are exclusive. Release this combination so the active app receives it.
            unregister(.dictationFinish)
        }
    }

    private func handle(_ id: EventHotKeyID, down: Bool) -> OSStatus {
        guard id.signature == Self.signature, let (action, trigger) = bindings.event(id.id, down: down)
        else { return OSStatus(eventNotHandledErr) }
        if trigger {
            if let recorder {
                guard recorder.window.isKeyWindow else { return noErr }
                if recording == action {
                    NSApp.stopModal()
                } else {
                    recorder.messageText = localizedText("Shortcut unavailable. Try another.")
                    recorder.layout()
                }
            } else {
                send?(action.rawValue)
            }
        }
        return noErr
    }

    private func register(_ key: TranslationKey, for action: ShortcutAction) -> Bool {
        guard handler != nil, key.modifiers & UInt32(cmdKey | optionKey | controlKey) != 0,
            Int(key.key) != kVK_F5, Int(key.key) != kVK_Escape, key.key < 128
        else { return false }
        let otherActions: [ShortcutAction] =
            action == .dictationFinish ? [.selection, .clipboard] : [.dictationFinish]
        // A saved finish key still conflicts with PP's other shortcuts while it is inactive.
        let reserved = otherActions.compactMap(saved)
        return bindings.replace(action, with: key, reserved: reserved) { id in
            guard let next = Self.reserve(key, id: id) else { return false }
            if let previous = hotKeys.updateValue(next, forKey: action) {
                UnregisterEventHotKey(previous)
            }
            return true
        }
    }

    private static func reserve(_ key: TranslationKey, id: UInt32) -> EventHotKeyRef? {
        var system: Unmanaged<CFArray>?
        if CopySymbolicHotKeys(&system) == noErr,
            let list = system?.takeRetainedValue() as? [[String: Any]],
            list.contains(where: {
                $0[kHISymbolicHotKeyEnabled] as? Bool == true
                    && $0[kHISymbolicHotKeyCode] as? UInt16 == key.key
                    && $0[kHISymbolicHotKeyModifiers] as? UInt32 == key.modifiers
            })
        {
            return nil
        }
        // Keep the previous binding live until macOS accepts the replacement.
        var next: EventHotKeyRef?
        let id = EventHotKeyID(signature: Self.signature, id: id)
        guard
            RegisterEventHotKey(
                UInt32(key.key), key.modifiers, id, GetApplicationEventTarget(),
                UInt32(kEventHotKeyExclusive), &next) == noErr, let next
        else { return nil }
        return next
    }

    func record(_ action: ShortcutAction) {
        guard recorder == nil else { return }
        let alert = NSAlert()
        alert.messageText = action.title
        alert.informativeText = localizedText("Press a key with ⌃, ⌥ or ⌘. F5 is reserved for dictation.")
        alert.addButton(withTitle: localizedText("Cancel")).keyEquivalent = "\u{1b}"
        recorder = alert
        recording = action
        var changed = false
        let monitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [weak self] event in
            guard let self, alert.window.isKeyWindow, event.window === alert.window else { return event }
            if event.keyCode == kVK_Escape { return event }
            guard !event.isARepeat else { return nil }
            guard
                let key = TranslationKey(
                    key: event.keyCode, flags: event.modifierFlags,
                    name: event.characters(byApplyingModifiers: []) ?? "")
            else {
                NSSound.beep()
                return nil
            }
            guard self.register(key, for: action) else {
                alert.messageText = localizedText("Shortcut unavailable. Try another.")
                alert.layout()
                return nil
            }
            UserDefaults.standard.set(try? JSONEncoder().encode(key), forKey: action.storage)
            if !action.isActive(whileDictating: self.dictationRecording) { self.unregister(action) }
            changed = true
            NSApp.stopModal()
            return nil
        }
        defer {
            if let monitor { NSEvent.removeMonitor(monitor) }
            recording = nil
            recorder = nil
            if changed { send?("preferences.refresh") }
        }
        alert.runModal()
    }

    private func unregister(_ action: ShortcutAction) {
        if let hotKey = hotKeys.removeValue(forKey: action) { UnregisterEventHotKey(hotKey) }
        bindings.clear(action)
    }

    func clear(_ action: ShortcutAction) {
        unregister(action)
        UserDefaults.standard.removeObject(forKey: action.storage)
        send?("preferences.refresh")
    }

    func stop() {
        if let recorder, NSApp.modalWindow === recorder.window { NSApp.abortModal() }
        for action in ShortcutAction.allCases { unregister(action) }
        if let handler { RemoveEventHandler(handler) }
        handler = nil
        send = nil
        dictationRecording = false
    }
}
