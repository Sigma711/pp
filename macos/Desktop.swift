import AppKit
import CoreServices
import Darwin
import Foundation
import NaturalLanguage

@MainActor
private final class DesktopAction: NSMenuItem {
    private let invoke: () -> Void

    init(title: String, invoke: @escaping () -> Void) {
        self.invoke = invoke
        super.init(title: title, action: #selector(performAction), keyEquivalent: "")
        target = self
    }

    required init(coder: NSCoder) { fatalError() }

    @objc private func performAction() { invoke() }
}

@MainActor
private final class Desktop: NSObject, NSApplicationDelegate, NSMenuDelegate {
    private struct MenuEntry: Decodable {
        let title: String
        let action: String?
        let state: Int
        let enabled: Bool
        let children: [MenuEntry]?
    }

    private let handler: @convention(c) (UnsafePointer<CChar>) -> Void
    private let status = NSStatusBar.system.statusItem(withLength: 28)
    private let menu = NSMenu()
    private var recording = false
    private var translating = false
    private lazy var toast = Bubble()
    private(set) lazy var cards: CardDeck = CardDeck { [weak self] id in
        guard let self else { return }
        if self.cards.count == 0 { self.stopMonitoring() }
        self.send("dismiss:\(id)")
    }
    private var outsideClick: Any?
    private var localClick: Any?

    init(handler: @escaping @convention(c) (UnsafePointer<CChar>) -> Void) {
        self.handler = handler
        super.init()
    }

    private func send(_ event: String) { event.withCString { handler($0) } }

    func applicationDidFinishLaunching(_ notification: Notification) {
        AppAppearance.current.apply()
        updateStatus(tooltip: "", symbol: "")
        menu.autoenablesItems = false
        menu.delegate = self
        status.menu = menu
        NSApp.servicesProvider = self
        Shortcut.shared.start { [weak self] in self?.send($0) }
        send("launch")
    }

    @objc(translateSelection:userData:error:)
    func translateSelection(
        _ pasteboard: NSPasteboard, userData: String?, error: AutoreleasingUnsafeMutablePointer<NSString?>
    ) {
        guard let text = pasteboard.string(forType: .string),
            !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty, !text.utf8.contains(0)
        else {
            report(localizedText("No readable selection. Select text and try again."))
            return
        }
        send("service:" + text)
    }

    func preferences(_ json: String, _ mode: String) {
        Preferences.shared.update(json, mode: mode) { [weak self] action in
            self?.send(action)
            DispatchQueue.main.async { self?.send("preferences.refresh") }
        }
    }

    func updates(_ json: String, _ mode: String) {
        About.shared.update(json, mode: mode) { [weak self] in self?.send($0) }
    }

    func applicationWillTerminate(_ notification: Notification) {
        Shortcut.shared.stop()
        send("quit")
        cards.hide()
    }

    func menuNeedsUpdate(_ menu: NSMenu) { send("menu") }

    static func validateMenu(_ json: String) -> Bool {
        guard let entries = try? JSONDecoder().decode([MenuEntry].self, from: Data(json.utf8)) else {
            return false
        }
        func flatten(_ items: [MenuEntry]) -> [MenuEntry] {
            items + items.flatMap { flatten($0.children ?? []) }
        }
        let all = flatten(entries)
        let actions = all.compactMap { $0.action }
        return actions.filter { $0.hasPrefix("target:") }.count == 103
            && actions.filter { $0.hasPrefix("interfaceLanguage:") }.count == I18n.supported.count + 1
            && !all.contains { $0.title.contains("%@") }
            && actions.contains("selection") && actions.contains("update.about")
    }

    func updateMenu(_ json: String) {
        guard let entries = try? JSONDecoder().decode([MenuEntry].self, from: Data(json.utf8)) else { return }
        buildMenu(menu, entries: entries)
    }

    private func buildMenu(_ menu: NSMenu, entries: [MenuEntry]) {
        menu.userInterfaceLayoutDirection = I18n.rightToLeft ? .rightToLeft : .leftToRight
        menu.removeAllItems()
        for entry in entries {
            guard !entry.title.isEmpty else {
                menu.addItem(.separator())
                continue
            }
            let item: NSMenuItem
            if let children = entry.children, !children.isEmpty {
                let submenu = NSMenu()
                submenu.autoenablesItems = false
                buildMenu(submenu, entries: children)
                item = NSMenuItem(title: entry.title, action: nil, keyEquivalent: "")
                item.submenu = submenu
            } else if let action = entry.action, !action.isEmpty {
                item = DesktopAction(title: entry.title) { [weak self] in self?.send(action) }
            } else {
                item = NSMenuItem(title: entry.title, action: nil, keyEquivalent: "")
            }
            if entry.title.count > 42 && !entry.enabled {
                item.toolTip = entry.title
                item.title = String(entry.title.prefix(41)) + "…"
            }
            if entry.action == "selection", let icon = NSApp.applicationIconImage.copy() as? NSImage {
                icon.size = NSSize(width: 18, height: 18)
                item.image = icon
            }
            item.representedObject = entry.action
            item.isEnabled = entry.enabled
            switch entry.state {
            case -1: item.state = .mixed
            case 1: item.state = .on
            default: item.state = .off
            }
            menu.addItem(item)
        }
    }

    func updateStatus(tooltip: String, symbol: String) {
        if symbol == "mic" || symbol.isEmpty {
            translating = UserDefaults.standard.bool(forKey: "translated")
        }
        recording = symbol == "recording"
        let label =
            tooltip.isEmpty
            ? localizedText(translating ? "Translate Dictation" : "Dictate Without Translating") : tooltip
        status.button?.image = .pipi(translated: translating, recording: recording)
        status.button?.setAccessibilityLabel(label)
        status.button?.toolTip = label
    }

    func notice(_ text: String) {
        toast.report(text, near: status.button, information: true)
    }

    func report(_ text: String) {
        toast.report(text, near: status.button)
    }

    func show(_ json: String) {
        guard let content = try? JSONDecoder().decode(CardContent.self, from: Data(json.utf8)) else { return }
        cards.show(content, at: NSEvent.mouseLocation)
        guard localClick == nil else { return }
        let clicks: NSEvent.EventTypeMask = [.leftMouseDown, .rightMouseDown, .otherMouseDown]
        outsideClick = NSEvent.addGlobalMonitorForEvents(matching: clicks) { [weak self] _ in
            MainActor.assumeIsolated { self?.cards.dismissOutside(nil) }
        }
        localClick = NSEvent.addLocalMonitorForEvents(matching: clicks) { [weak self] event in
            MainActor.assumeIsolated { self?.cards.dismissOutside(event.window) }
            return event
        }
    }

    private func stopMonitoring() {
        if let localClick { NSEvent.removeMonitor(localClick) }
        localClick = nil
        if let outsideClick { NSEvent.removeMonitor(outsideClick) }
        outsideClick = nil
    }
}

@MainActor private var desktop: Desktop?

@_cdecl("pp_ui_run")
@MainActor
public func run(_ handler: @escaping @convention(c) (UnsafePointer<CChar>) -> Void) {
    let app = NSApplication.shared
    let window = Desktop(handler: handler)
    desktop = window
    app.delegate = window
    app.run()
    desktop = nil
}

@_cdecl("pp_ui_call")
@MainActor
public func call(
    _ op: UnsafePointer<CChar>, _ key: UnsafePointer<CChar>, _ value: UnsafePointer<CChar>
) -> UnsafeMutablePointer<CChar>? {
    let key = String(cString: key)
    let value = String(cString: value)
    switch String(cString: op) {
    case "t": return duplicate(value.isEmpty ? localizedText(key) : localizedText(key, value))
    case "label": return duplicate(I18n.locale.localizedString(forIdentifier: key))
    case "locales": return duplicate(I18n.supported.joined(separator: ","))
    case "selfName":
        return duplicate(key == "id" ? "Bahasa" : Locale(identifier: key).localizedString(forIdentifier: key))
    case "read": return duplicate(readPreference(key))
    case "write": writePreference(key, value)
    case "copy":
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(key, forType: .string)
    case "paste": return duplicate(NSPasteboard.general.string(forType: .string))
    case "dictionary":
        let length = key.utf16.count
        guard length > 0 else { return nil }
        let definition = DCSCopyTextDefinition(nil, key as CFString, CFRange(location: 0, length: length))
        let text = definition?.takeRetainedValue() as String?
        return duplicate(text.map(DictionaryLayout.format))
    case "status": desktop?.updateStatus(tooltip: key, symbol: value)
    case "notice": desktop?.notice(key)
    case "toast": desktop?.report(key)
    case "show": desktop?.show(key)
    case "hide": desktop?.cards.hide()
    case "dismissCard":
        if let id = UInt64(key) { desktop?.cards.close(id) }
    case "count": return duplicate(String(desktop?.cards.count ?? 0))
    case "transient": return duplicate(desktop?.cards.transient.map(String.init) ?? "")
    case "validateMenu": return duplicate(Desktop.validateMenu(key) ? "1" : "0")
    case "menu": desktop?.updateMenu(key)
    case "updates": desktop?.updates(key, value)
    case "preferences": desktop?.preferences(key, value)
    case "recordingShortcut": return duplicate(Shortcut.shared.isRecording ? "1" : "0")
    case "shortcut": Shortcut.shared.record()
    case "clearShortcut": Shortcut.shared.clear()
    case "shortcutLabel": return duplicate(Shortcut.shared.label)
    case "detect": return duplicate(detectLanguage(key))
    case "privacy":
        guard let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?" + key)
        else { return nil }
        return duplicate(NSWorkspace.shared.open(url) ? "1" : "0")
    case "confirm":
        let alert = NSAlert()
        alert.messageText = key
        alert.informativeText = value
        alert.addButton(withTitle: localizedText("Enable"))
        alert.addButton(withTitle: localizedText("Cancel"))
        return duplicate(alert.runModal() == .alertFirstButtonReturn ? "1" : "0")
    case "exit": DispatchQueue.main.async { NSApp.terminate(nil) }
    default: break
    }
    return nil
}

private func duplicate(_ text: String?) -> UnsafeMutablePointer<CChar>? {
    text?.withCString { strdup($0) }
}

private func readPreference(_ key: String) -> String? {
    let prefs = UserDefaults.standard
    if key == "translated" || key == "independentChunks" { return prefs.bool(forKey: key) ? "1" : "0" }
    return prefs.string(forKey: key)
}

private func writePreference(_ key: String, _ value: String) {
    let prefs = UserDefaults.standard
    switch key {
    case "translated", "independentChunks": prefs.set(value == "1", forKey: key)
    case "interfaceLanguage" where value.isEmpty: prefs.removeObject(forKey: key)
    default: prefs.set(value, forKey: key)
    }
}

private func detectLanguage(_ text: String) -> String {
    let language = NLLanguageRecognizer.dominantLanguage(for: text)?.rawValue ?? ""
    if language == "zh-Hans" || language == "zh-Hant" { return "zh" }
    if language == "fil" { return "tl" }
    return language
}
