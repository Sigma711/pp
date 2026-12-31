import AppKit
import CoreServices
import Darwin
import Foundation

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
    private struct CardContent: Decodable {
        let title: String
        let original: String
        let body: String
        let note: String
    }

    private struct MenuEntry: Decodable {
        let title: String
        let action: String?
        let state: Int
        let enabled: Bool
        let children: [MenuEntry]?
    }

    private let handler: @convention(c) (UnsafePointer<CChar>) -> Void
    private let status = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
    private let menu = NSMenu()
    private lazy var toast = Bubble()
    private var panel: Bubble?
    private var panelAnchor = NSPoint.zero
    private var outsideClick: Any?
    private var localClick: Any?
    private var cardState = CardState()

    init(handler: @escaping @convention(c) (UnsafePointer<CChar>) -> Void) {
        self.handler = handler
        super.init()
    }

    private func send(_ event: String) { event.withCString { handler($0) } }

    func applicationDidFinishLaunching(_ notification: Notification) {
        updateStatus(tooltip: "", symbol: "")
        menu.autoenablesItems = false
        menu.delegate = self
        status.menu = menu
        send("launch")
    }

    func applicationWillTerminate(_ notification: Notification) {
        send("quit")
        hide()
    }

    func menuNeedsUpdate(_ menu: NSMenu) { send("menu") }

    static func validateMenu(_ json: String) -> Bool {
        guard let entries = try? JSONDecoder().decode([MenuEntry].self, from: Data(json.utf8)) else {
            return false
        }
        let actions = entries.flatMap { $0.children ?? [] }.compactMap { $0.action }
        return actions.filter { $0.hasPrefix("target:") }.count == 102
            && actions.filter { $0.hasPrefix("interfaceLanguage:") }.count == 6
            && !entries.contains { $0.title.contains("%@") }
    }

    func updateMenu(_ json: String) {
        guard let entries = try? JSONDecoder().decode([MenuEntry].self, from: Data(json.utf8)) else { return }
        buildMenu(menu, entries: entries)
    }

    private func buildMenu(_ menu: NSMenu, entries: [MenuEntry]) {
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

    func updateProgress(_ text: String) {
        menu.items.first { ($0.representedObject as? String) == "update.progress" }?.title = text
        status.button?.toolTip = text
    }

    func updateStatus(tooltip: String, symbol: String) {
        let label = tooltip.isEmpty ? T("PP · Look Up & Dictate") : tooltip
        let image = symbol.isEmpty ? nil : NSImage(systemSymbolName: symbol, accessibilityDescription: label)
        status.button?.image = image ?? .pipi()
        status.button?.toolTip = label
    }

    func notice(_ text: String) {
        toast.report(text, near: status.button, information: true)
    }

    func report(_ text: String) {
        updateStatus(tooltip: text, symbol: "")
        toast.report(text, near: status.button)
    }

    func show(_ json: String) {
        guard let content = try? JSONDecoder().decode(CardContent.self, from: Data(json.utf8)) else { return }
        let bubble: Bubble
        if let panel {
            bubble = panel
        } else {
            bubble = Bubble()
            panel = bubble
            panelAnchor = NSEvent.mouseLocation
            let clicks: NSEvent.EventTypeMask = [.leftMouseDown, .rightMouseDown, .otherMouseDown]
            outsideClick = NSEvent.addGlobalMonitorForEvents(matching: clicks) {
                [weak self] _ in
                MainActor.assumeIsolated { self?.dismissOutside(inside: false) }
            }
            localClick = NSEvent.addLocalMonitorForEvents(matching: clicks) { [weak self] event in
                MainActor.assumeIsolated {
                    self?.dismissOutside(inside: event.window === self?.panel)
                }
                return event
            }
        }
        bubble.show(
            Card(
                title: content.title, original: content.original, bodyText: content.body, note: content.note,
                close: { [weak self] in self?.send("close") }, state: cardState
            ), at: panelAnchor)
    }

    private func dismissOutside(inside: Bool) {
        if panel != nil && cardState.shouldDismiss(inside: inside) { send("close") }
    }

    func hide() {
        if let localClick { NSEvent.removeMonitor(localClick) }
        localClick = nil
        cardState = CardState()
        if let outsideClick { NSEvent.removeMonitor(outsideClick) }
        outsideClick = nil
        panel?.orderOut(nil)
        panel?.contentView = nil
        panel = nil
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
    case "t": return duplicate(value.isEmpty ? T(key) : T(key, value))
    case "label": return duplicate(I18n.locale.localizedString(forIdentifier: key))
    case "selfName": return duplicate(Locale(identifier: key).localizedString(forIdentifier: key))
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
    case "hide": desktop?.hide()
    case "validateMenu": return duplicate(Desktop.validateMenu(key) ? "1" : "0")
    case "menu": desktop?.updateMenu(key)
    case "progress": desktop?.updateProgress(key)
    case "notes":
        if let url = URL(string: "https://github.com/Sigma711/pp/releases/tag/v" + key) {
            NSWorkspace.shared.open(url)
        }
    case "privacy":
        guard let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?" + key)
        else { return nil }
        return duplicate(NSWorkspace.shared.open(url) ? "1" : "0")
    case "confirm":
        let alert = NSAlert()
        alert.messageText = key
        alert.informativeText = value
        alert.addButton(withTitle: T("Enable"))
        alert.addButton(withTitle: T("Cancel"))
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
