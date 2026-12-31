import AppKit
import Carbon.HIToolbox

struct SelectionKey: Codable {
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

@MainActor
final class Shortcut {
    static let shared = Shortcut()
    private static let signature: UInt32 = 0x5050_534C  // PPSL
    private let storage = "selectionShortcut"
    private var send: ((String) -> Void)?
    private var handler: EventHandlerRef?
    private var hotKey: EventHotKeyRef?
    private var binding: SelectionKey?
    private var recorder: NSWindow?
    private var generation: UInt32 = 0
    private var pressed = false

    var isRecording: Bool { recorder != nil }

    var label: String {
        guard let binding else { return "" }
        return hotKey == nil ? localizedText("%@ (unavailable)", binding.label) : binding.label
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
        if let data = UserDefaults.standard.data(forKey: storage),
            let saved = try? JSONDecoder().decode(SelectionKey.self, from: data)
        {
            binding = saved
            _ = register(saved)
        }
    }

    private func handle(_ id: EventHotKeyID, down: Bool) -> OSStatus {
        guard id.signature == Self.signature, hotKey != nil, id.id == generation else {
            return OSStatus(eventNotHandledErr)
        }
        let trigger = down && !pressed
        pressed = down
        if trigger {
            if let recorder {
                if recorder.isKeyWindow { NSApp.stopModal() }
            } else {
                send?("selection")
            }
        }
        return noErr
    }

    private func register(_ key: SelectionKey) -> Bool {
        guard handler != nil, key.modifiers & UInt32(cmdKey | optionKey | controlKey) != 0,
            Int(key.key) != kVK_F5, Int(key.key) != kVK_Escape, key.key < 128
        else { return false }
        if hotKey != nil, binding?.key == key.key, binding?.modifiers == key.modifiers { return true }
        var system: Unmanaged<CFArray>?
        if CopySymbolicHotKeys(&system) == noErr,
            let list = system?.takeRetainedValue() as? [[String: Any]],
            list.contains(where: {
                $0[kHISymbolicHotKeyEnabled] as? Bool == true
                    && $0[kHISymbolicHotKeyCode] as? UInt16 == key.key
                    && $0[kHISymbolicHotKeyModifiers] as? UInt32 == key.modifiers
            })
        {
            return false
        }
        // Keep the previous binding live until macOS accepts the replacement.
        var next: EventHotKeyRef?
        let id = EventHotKeyID(signature: Self.signature, id: generation &+ 1)
        guard
            RegisterEventHotKey(
                UInt32(key.key), key.modifiers, id, GetApplicationEventTarget(),
                UInt32(kEventHotKeyExclusive), &next) == noErr, let next
        else { return false }
        unregister()
        generation = id.id
        hotKey = next
        binding = key
        return true
    }

    func record() {
        guard recorder == nil else { return }
        let alert = NSAlert()
        alert.messageText = localizedText("Record a translation shortcut")
        alert.informativeText = localizedText("Press a key with ⌃, ⌥ or ⌘. F5 is reserved for dictation.")
        alert.addButton(withTitle: localizedText("Cancel")).keyEquivalent = "\u{1b}"
        recorder = alert.window
        var changed = false
        let monitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [weak self] event in
            guard let self, alert.window.isKeyWindow, event.window === alert.window else { return event }
            if event.keyCode == kVK_Escape { return event }
            guard !event.isARepeat else { return nil }
            guard
                let key = SelectionKey(
                    key: event.keyCode, flags: event.modifierFlags,
                    name: event.characters(byApplyingModifiers: []) ?? "")
            else {
                NSSound.beep()
                return nil
            }
            guard self.register(key) else {
                alert.messageText = localizedText("Shortcut unavailable. Try another.")
                alert.layout()
                return nil
            }
            UserDefaults.standard.set(try? JSONEncoder().encode(key), forKey: self.storage)
            changed = true
            NSApp.stopModal()
            return nil
        }
        defer {
            if let monitor { NSEvent.removeMonitor(monitor) }
            recorder = nil
            if changed { send?("preferences.refresh") }
        }
        alert.runModal()
    }

    private func unregister() {
        if let hotKey { UnregisterEventHotKey(hotKey) }
        hotKey = nil
        pressed = false
    }

    func clear() {
        unregister()
        binding = nil
        UserDefaults.standard.removeObject(forKey: storage)
        send?("preferences.refresh")
    }

    func stop() {
        if let recorder, NSApp.modalWindow === recorder { NSApp.abortModal() }
        unregister()
        if let handler { RemoveEventHandler(handler) }
        handler = nil
        send = nil
    }
}
