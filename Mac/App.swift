import AppKit
import ApplicationServices
import CoreServices
import ServiceManagement
import Speech
import SwiftUI

@MainActor final class ActionItem: NSMenuItem {
    private let actionBlock: () -> Void
    init(_ title: String, _ block: @escaping () -> Void) {
        actionBlock = block
        super.init(title: title, action: #selector(performBlock), keyEquivalent: "")
        target = self
    }
    required init(coder: NSCoder) { fatalError() }
    @objc private func performBlock() { actionBlock() }
}

@MainActor final class App: NSObject, NSApplicationDelegate, NSMenuDelegate {
    private let status = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
    private let hook = F5Hook(), lookup = LookupHook(), mapping = MicMapping()
    private let voice = Voice(), prefs = UserDefaults.standard
    private var bubble: Bubble?
    private var listening = false, installed = false
    private var point = NSPoint.zero
    private var request: UInt64 = 0
    private var outside: Any?
    private var language: Language {
        Language.list.first { $0.code == prefs.string(forKey: "target") }
            ?? Language(code: "zh", name: "Chinese")
    }
    private var locale: String { prefs.string(forKey: "voice") ?? "zh-CN" }
    private var translated: Bool { prefs.bool(forKey: "translated") }

    func applicationDidFinishLaunching(_ notification: Notification) {
        status.button?.image = .pipi()
        status.button?.toolTip = T("PP · Look Up & Dictate")
        let menu = NSMenu()
        menu.delegate = self
        status.menu = menu
        if mapping.enabled { recover() }
        connect()
    }

    private func connect() {
        guard !Lifecycle.pending else { return }
        guard AXIsProcessTrusted() else {
            installed = false
            hook.uninstall()
            lookup.uninstall()
            return
        }
        installed = hook.install { [weak self] in
            self?.toggle()
        }
        if !listening { lookup.install { [weak self] in self?.search($0) } }
    }

    private func recover() {
        do { try mapping.restore() } catch { warning(error) }
    }
    private var message: String?
    private var unsent: String?
    private func indicate(_ text: String? = nil, symbol: String? = nil) {
        message = text
        status.button?.image =
            symbol.flatMap { NSImage(systemSymbolName: $0, accessibilityDescription: text) } ?? .pipi()
        status.button?.toolTip = text ?? T("PP · Look Up & Dictate")
    }
    private lazy var toast = Bubble()
    private func report(_ text: String) {
        indicate(text)
        toast.report(text, near: status.button)
    }
    private func warning(_ error: Error) { report(error.localizedDescription) }

}

// MARK: - Menu bar
extension App {
    private func lifecycleItems(_ menu: NSMenu) {
        let approval = Lifecycle.loginRequiresApproval
        let enabled = Lifecycle.loginEnabled || approval
        let login = ActionItem(T("Open at Login")) { [weak self] in
            Task { @MainActor in
                do {
                    try await Lifecycle.setLogin(!enabled)
                    self?.indicate(Lifecycle.loginRequiresApproval ? T("Allow PP in Login Items") : nil)
                } catch { self?.warning(error) }
            }
        }
        login.state = approval ? .mixed : (enabled ? .on : .off)
        login.isEnabled = !Lifecycle.pending && !listening
        menu.addItem(login)
        if approval {
            menu.addItem(ActionItem(T("Open Login Items…")) { SMAppService.openSystemSettingsLoginItems() })
        }
        let removal = NSMenu()
        removal.addItem(
            ActionItem(T("Move to Trash and Clear Settings")) { [weak self] in
                guard let self, !Lifecycle.pending, !self.listening else { return }
                self.close()
                self.lookup.uninstall()
                self.hook.uninstall()
                Task { @MainActor in
                    do {
                        try await Lifecycle.uninstall(self.mapping)
                        NSApp.terminate(nil)
                    } catch {
                        self.warning(error)
                        self.connect()
                    }
                }
            })
        submenu(menu, T("Uninstall PP"), removal)
        menu.items.last?.isEnabled = !Lifecycle.pending && !listening
    }

    func menuNeedsUpdate(_ menu: NSMenu) {
        connect()
        menu.removeAllItems()
        menu.autoenablesItems = false
        if let message {
            let info = NSMenuItem(
                title: String(message.prefix(26)) + (message.count > 26 ? "…" : ""), action: nil,
                keyEquivalent: "")
            info.toolTip = message
            info.isEnabled = false
            menu.addItem(info)
        }
        if listening {
            menu.addItem(ActionItem(T("Cancel Dictation")) { [weak self] in self?.close() })
        }
        if let unsent {
            menu.addItem(
                ActionItem(T("Copy Uninserted Text")) { [weak self] in
                    NSPasteboard.general.clearContents()
                    NSPasteboard.general.setString(unsent, forType: .string)
                    self?.unsent = nil
                })
            menu.addItem(ActionItem(T("Discard Uninserted Text")) { [weak self] in self?.unsent = nil })
        }
        let clipboard = ActionItem(T("Translate Clipboard")) { [weak self] in
            guard let text = NSPasteboard.general.string(forType: .string),
                !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
            else {
                self?.report(T("Copy text before translating."))
                return
            }
            self?.search(text)
        }
        clipboard.isEnabled = !listening && !Lifecycle.pending
        menu.addItem(clipboard)
        if !Voice.authorized {
            menu.addItem(
                ActionItem(T("Allow Microphone & Speech Recognition…")) { [weak self] in
                    Task { @MainActor in
                        do {
                            try await Voice.authorize()
                            self?.indicate()
                        } catch { self?.warning(error) }
                    }
                })
        }
        if !AXIsProcessTrusted() {
            menu.addItem(
                ActionItem(T("Allow Accessibility Access…")) {
                    _ = AXIsProcessTrustedWithOptions(["AXTrustedCheckOptionPrompt": true] as CFDictionary)
                })
        } else {
            menu.addItem(
                ActionItem(installed ? T("Look Up Enabled · F5 to Dictate") : T("Reconnect F5")) {
                    [weak self] in self?.connect()
                })
            menu.items.last?.isEnabled = !installed
        }
        let map = ActionItem(mapping.enabled ? T("Restore Microphone Key") : T("Remap Microphone Key to F5…"))
        { [weak self] in
            guard let self else { return }
            if self.mapping.enabled {
                self.recover()
                return
            }
            let alert = NSAlert()
            alert.messageText = T("Use the microphone key for dictation?")
            alert.informativeText = T("PP will map the microphone key on this keyboard to F5 until you quit.")
            alert.addButton(withTitle: T("Enable"))
            alert.addButton(withTitle: T("Cancel"))
            if alert.runModal() == .alertFirstButtonReturn {
                do { try self.mapping.enable() } catch { self.warning(error) }
            }
        }
        map.isEnabled = !Lifecycle.pending && (installed || mapping.enabled)
        menu.addItem(map)
        menu.addItem(.separator())
        let languages = NSMenu()
        let selectedCode = language.code
        let options = Language.list.map { ($0.code, $0.label) }.sorted {
            $0.1.localizedStandardCompare($1.1) == .orderedAscending
        }
        for (code, label) in options {
            let item = ActionItem(label) { [weak self] in self?.prefs.set(code, forKey: "target") }
            item.state = selectedCode == code ? .on : .off
            languages.addItem(item)
        }
        submenu(menu, T("Translate to %@", language.label), languages)
        let voices = NSMenu()
        for code in SFSpeechRecognizer.supportedLocales().map({ $0.identifier }).sorted() {
            let item = ActionItem(dictationLanguageName(code)) { [weak self] in
                self?.prefs.set(code, forKey: "voice")
            }
            item.state =
                code.replacingOccurrences(of: "_", with: "-")
                    == locale.replacingOccurrences(of: "_", with: "-") ? .on : .off
            voices.addItem(item)
        }
        submenu(menu, T("Dictation Language · %@", dictationLanguageName(locale)), voices)
        for mode in [false, true] {
            let item = ActionItem(
                mode ? T("Dictate and Translate to %@", language.label) : T("Dictate Without Translating")
            ) { [weak self] in
                self?.prefs.set(mode, forKey: "translated")
            }
            item.state = translated == mode ? .on : .off
            menu.addItem(item)
        }
        menu.addItem(.separator())
        let context = ActionItem(T("Use Previous Context in Long Texts")) { [weak self] in
            guard let self else { return }
            self.prefs.set(!self.prefs.bool(forKey: "independentChunks"), forKey: "independentChunks")
        }
        context.state = prefs.bool(forKey: "independentChunks") ? .off : .on
        menu.addItem(context)
        let interface = NSMenu()
        for code in [nil] + I18n.supported.map(Optional.some) {
            let title =
                code.flatMap { Locale(identifier: $0).localizedString(forIdentifier: $0) }
                ?? T("System Default")
            let item = ActionItem(title) { [weak self] in
                I18n.override = code
                if self?.listening == false { self?.indicate() }
            }
            item.state = I18n.override == code ? .on : .off
            interface.addItem(item)
        }
        submenu(menu, T("Interface Language"), interface)
        lifecycleItems(menu)
        menu.addItem(ActionItem(T("Quit PP")) { NSApp.terminate(nil) })
        menu.items.last?.isEnabled = !Lifecycle.pending
    }

    private func dictationLanguageName(_ identifier: String) -> String {
        I18n.locale.localizedString(forIdentifier: identifier) ?? identifier
    }

    private func submenu(_ menu: NSMenu, _ title: String, _ child: NSMenu) {
        let item = NSMenuItem(title: title, action: nil, keyEquivalent: "")
        item.submenu = child
        menu.addItem(item)
    }

}

// MARK: - Queries and dictation
extension App {
    private func close() {
        indicate()
        request = pp_next()
        if let outside {
            NSEvent.removeMonitor(outside)
            self.outside = nil
        }
        voice.cancel()
        if listening {
            listening = false
            connect()
        }
        bubble?.orderOut(nil)
        bubble = nil
    }

    private func show(_ title: String, _ original: String, _ text: String, _ note: String = "") {
        let panel = bubble ?? Bubble()
        bubble = panel
        panel.show(
            Card(
                title: title, original: original, bodyText: text, note: note,
                close: { [weak self] in self?.close() }),
            at: point)
    }

    private func search(_ text: String) {
        guard !listening else { return }
        close()
        point = NSEvent.mouseLocation
        outside = NSEvent.addGlobalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown]) {
            [weak self] _ in
            MainActor.assumeIsolated { self?.close() }
        }
        let definition =
            text.utf16.count < 65
            ? DCSCopyTextDefinition(nil, text as CFString, CFRange(location: 0, length: text.utf16.count))?
                .takeRetainedValue() as String? : nil
        show(T("Translating to %@…", language.label), text, definition ?? "")
        translate(text, language) { [weak self] result in
            guard let self, self.bubble?.isVisible == true else { return }
            if let result {
                self.show(T("Translation"), text, result, definition ?? "")
            } else {
                if let definition { self.show(T("Dictionary"), text, definition) } else { self.close() }
                self.report(T("Local translation failed. Try a shorter selection."))
            }
        }
    }

    private func translate(_ text: String, _ lang: Language, done: @escaping (String?) -> Void) {
        let id = request
        let context = !prefs.bool(forKey: "independentChunks")
        Task {
            let result = await Task.detached(priority: .userInitiated) {
                Translator.run(text, lang.name, id, context: context)
            }
            .value
            if id == request { done(result) }
        }
    }

    private func toggle() {
        guard !Lifecycle.pending else { return }
        if listening {
            voice.stop()
            return
        }
        close()
        guard Voice.authorized else {
            report(T("Allow microphone and speech recognition from the PP menu."))
            return
        }
        guard let target = Target.capture() else {
            report(T("Click in an editable text field first."))
            return
        }
        let destination = translated ? language : nil
        listening = true
        lookup.uninstall()
        indicate(T("Preparing to dictate…"), symbol: "mic")
        voice.start(
            locale: locale,
            started: { [weak self] in
                self?.indicate(T("Listening · Press F5 to stop"), symbol: "waveform")
            },
            done: { [weak self] result in
                guard let self else { return }
                self.listening = false
                self.connect()
                switch result {
                case .failure(let error): self.warning(error)
                case .success(let text):
                    guard let destination else {
                        self.insert(text, target)
                        return
                    }
                    self.indicate(T("Translating to %@…", destination.label), symbol: "character.bubble")
                    self.translate(text, destination) { [weak self] output in
                        if let output {
                            self?.insert(output, target)
                        } else {
                            self?.unsent = text
                            self?.report(T("Translation failed. Copy the original from the PP menu."))
                        }
                    }
                }
            })
    }
    private func insert(_ text: String, _ target: Target) {
        if target.insert(text) {
            close()
        } else {
            unsent = text
            report(T("Text wasn’t inserted. Copy it from the PP menu."))
        }
    }
    func applicationWillTerminate(_ notification: Notification) {
        close()
        lookup.uninstall()
        hook.uninstall()
        if mapping.enabled { recover() }
    }
}
