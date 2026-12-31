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
    private let voice = Voice(), bubble = Bubble(), prefs = UserDefaults.standard
    private var listening = false, installed = false
    private var point = NSPoint.zero
    private var request: UInt64 = 0
    private var outside: Any?
    private var language: Language {
        Language.list.first { $0.code == prefs.string(forKey: "target") }
            ?? Language(code: "zh", name: "Chinese", label: "中文")
    }
    private var locale: String { prefs.string(forKey: "voice") ?? "zh-CN" }
    private var translated: Bool { prefs.bool(forKey: "translated") }

    func applicationDidFinishLaunching(_ notification: Notification) {
        status.button?.image = .pipi()
        status.button?.toolTip = "PP · 查词与听写"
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
        status.button?.toolTip = text ?? "PP · 查词与听写"
    }
    private let toast = Bubble()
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
        let login = ActionItem("登录时自动启动") { [weak self] in
            Task { @MainActor in
                do {
                    try await Lifecycle.setLogin(!enabled)
                    self?.indicate(Lifecycle.loginRequiresApproval ? "请在系统登录项中允许 PP" : nil)
                } catch { self?.warning(error) }
            }
        }
        login.state = approval ? .mixed : (enabled ? .on : .off)
        login.isEnabled = !Lifecycle.pending && !listening
        menu.addItem(login)
        if approval {
            menu.addItem(ActionItem("打开系统登录项以批准…") { SMAppService.openSystemSettingsLoginItems() })
        }
        let removal = NSMenu()
        removal.addItem(
            ActionItem("确认移到废纸篓并清除设置") { [weak self] in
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
        submenu(menu, "卸载 PP", removal)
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
            menu.addItem(ActionItem("取消听写") { [weak self] in self?.close() })
        }
        if let unsent {
            menu.addItem(
                ActionItem("复制上次未写入的文本") { [weak self] in
                    NSPasteboard.general.clearContents()
                    NSPasteboard.general.setString(unsent, forType: .string)
                    self?.unsent = nil
                })
            menu.addItem(ActionItem("丢弃未写入的文本") { [weak self] in self?.unsent = nil })
        }
        if !Voice.authorized {
            menu.addItem(
                ActionItem("授权麦克风和语音识别…") { [weak self] in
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
                ActionItem("允许辅助功能…") {
                    _ = AXIsProcessTrustedWithOptions(["AXTrustedCheckOptionPrompt": true] as CFDictionary)
                })
        } else {
            menu.addItem(
                ActionItem(installed ? "查词已开启  ·  F5 听写" : "重新连接 F5") { [weak self] in self?.connect() })
            menu.items.last?.isEnabled = !installed
        }
        let map = ActionItem(mapping.enabled ? "恢复麦克风键" : "将麦克风键临时映射为 F5…") { [weak self] in
            guard let self else { return }
            if self.mapping.enabled {
                self.recover()
                return
            }
            let alert = NSAlert()
            alert.messageText = "本次运行使用麦克风键听写？"
            alert.informativeText = "将当前键盘的麦克风键映射为 F5。退出 PP 时恢复。"
            alert.addButton(withTitle: "开启")
            alert.addButton(withTitle: "取消")
            if alert.runModal() == .alertFirstButtonReturn {
                do { try self.mapping.enable() } catch { self.warning(error) }
            }
        }
        map.isEnabled = !Lifecycle.pending && (installed || mapping.enabled)
        menu.addItem(map)
        menu.addItem(.separator())
        let languages = NSMenu()
        for lang in Language.list.sorted(by: {
            $0.label.localizedStandardCompare($1.label) == .orderedAscending
        }) {
            let item = ActionItem(lang.label) { [weak self] in self?.prefs.set(lang.code, forKey: "target") }
            item.state = language.code == lang.code ? .on : .off
            languages.addItem(item)
        }
        submenu(menu, "译为 · " + language.label, languages)
        let voices = NSMenu()
        let zh = Locale(identifier: "zh-CN")
        for code in SFSpeechRecognizer.supportedLocales().map({ $0.identifier }).sorted() {
            let item = ActionItem(zh.localizedString(forIdentifier: code) ?? code) { [weak self] in
                self?.prefs.set(code, forKey: "voice")
            }
            item.state =
                code.replacingOccurrences(of: "_", with: "-")
                    == locale.replacingOccurrences(of: "_", with: "-") ? .on : .off
            voices.addItem(item)
        }
        submenu(menu, "听写语言 · " + (zh.localizedString(forIdentifier: locale) ?? locale), voices)
        for mode in [false, true] {
            let item = ActionItem(mode ? "听写后译为" + language.label : "听写原文") { [weak self] in
                self?.prefs.set(mode, forKey: "translated")
            }
            item.state = translated == mode ? .on : .off
            menu.addItem(item)
        }
        menu.addItem(.separator())
        lifecycleItems(menu)
        menu.addItem(ActionItem("退出 PP") { NSApp.terminate(nil) })
        menu.items.last?.isEnabled = !Lifecycle.pending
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
        bubble.orderOut(nil)
        bubble.contentView = nil
    }

    private func show(_ title: String, _ original: String, _ text: String, _ note: String = "") {
        bubble.show(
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
        show("正在译为" + language.label, text, definition ?? "")
        translate(text, language) { [weak self] result in
            guard let self, self.bubble.isVisible else { return }
            if let result {
                self.show("译文", text, result, definition ?? "")
            } else {
                if let definition { self.show("词典", text, definition) } else { self.close() }
                self.report("本地翻译失败，请缩短内容后重试")
            }
        }
    }

    private func translate(_ text: String, _ lang: Language, done: @escaping (String?) -> Void) {
        let id = request
        Task {
            let result = await Task.detached(priority: .userInitiated) { Translator.run(text, lang.name, id) }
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
            report("请从菜单授权麦克风和语音识别")
            return
        }
        guard let target = Target.capture() else {
            report("请先点入可编辑的文本框")
            return
        }
        let destination = translated ? language : nil
        listening = true
        lookup.uninstall()
        indicate("准备听写", symbol: "mic")
        voice.start(
            locale: locale,
            partial: { [weak self] _ in
                if self?.message != "正在听写 · 再按 F5 结束" {
                    self?.indicate("正在听写 · 再按 F5 结束", symbol: "waveform")
                }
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
                    self.indicate("正在译为" + destination.label, symbol: "character.bubble")
                    self.translate(text, destination) { [weak self] output in
                        if let output {
                            self?.insert(output, target)
                        } else {
                            self?.unsent = text
                            self?.report("翻译失败，可从菜单复制原文")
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
            report("未写入，可从菜单复制")
        }
    }
    func applicationWillTerminate(_ notification: Notification) {
        close()
        lookup.uninstall()
        hook.uninstall()
        if mapping.enabled { recover() }
    }
}
