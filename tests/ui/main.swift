import AppKit
import SwiftUI

@MainActor
private func snapshot(_ window: NSWindow) -> Data? {
    guard let content = window.contentView else { return nil }
    window.setContentSize(content.fittingSize)
    let frame = content.superview ?? content
    frame.layoutSubtreeIfNeeded()
    guard let image = frame.bitmapImageRepForCachingDisplay(in: frame.bounds) else { return nil }
    frame.cacheDisplay(in: frame.bounds, to: image)
    return image.representation(using: .png, properties: [:])
}

@MainActor
private func settingsJSON(frequency: String, target: String = "", clipboardShortcut: String = "⌥⇧T") -> String
{
    let locale = I18n.locale
    let languages = ["zh", "zh-TR", "en", "fr", "es"].map { code in
        [
            "code": code,
            "name": locale.localizedString(forIdentifier: code == "zh-TR" ? "zh-Hant" : code) ?? code,
        ]
    }
    let info: [String: Any] = [
        "languages": languages, "routes": ["*": "zh", "zh": "en"], "shortcut": "⌥T",
        "target": target, "useContext": true, "clipboardShortcut": clipboardShortcut,
        "voices": ["zh-CN", "en-US"].map {
            ["code": $0, "name": locale.localizedString(forIdentifier: $0) ?? $0]
        },
        "dictationFinishShortcut": "",
        "voice": "zh-CN", "dictationTarget": locale.localizedString(forIdentifier: "en") ?? "English",
        "translateDictation": true, "mapping": false, "accessibility": true,
        "connected": true, "audioAllowed": false, "canRemove": true,
        "interfaceOptions": [["code": "", "name": localizedText("System Default")]]
            + I18n.supported.map { code in
                let name =
                    code == "id" ? "Bahasa" : Locale(identifier: code).localizedString(forIdentifier: code)
                return ["code": code, "name": name ?? code]
            },
        "interfaceCode": I18n.code,
        "frequency": frequency, "automatic": false, "busy": false, "login": 0,
    ]
    return String(decoding: try! JSONSerialization.data(withJSONObject: info), as: UTF8.self)
}

@MainActor
private func captureSettings(in path: String) throws {
    let appearance = AppAppearance.current
    precondition(appearance == .light || appearance == .dark)
    appearance.apply()
    let folder = URL(fileURLWithPath: path, isDirectory: true)
    let suffix = appearance == .light ? "Light" : "Dark"
    for (page, name) in [
        (PreferencesPage.translation, "Settings"), (.general, "General"), (.dictation, "DictationSettings"),
    ] {
        var window: NSWindow?
        Preferences(initialPage: page).update(
            settingsJSON(frequency: "daily"), mode: "show", present: { window = $0 }, send: { _ in })
        guard let window, !window.isVisible, let png = snapshot(window) else {
            throw CocoaError(.fileWriteUnknown)
        }
        try png.write(to: folder.appendingPathComponent("\(name)-\(suffix).png"))
    }
}

@MainActor
private func captureDictation(in path: String) throws {
    let suffix = AppAppearance.current == .light ? "Light" : "Dark"
    let folder = URL(fileURLWithPath: path, isDirectory: true)
    let source = "今天下午我会把更新说明整理好，发到项目群里。请大家周五之前看一下。"
    let examples: [(String, String?)] = [
        ("Dictation", nil),
        (
            "DictationTranslated",
            "I’ll finish the release notes this afternoon and share them in the project channel. Please take a look by Friday."
        ),
    ]
    for (name, translation) in examples {
        var window: NSPanel?
        let panel = DictationPanel(present: { window = $0 }, onFinish: {})
        panel.show(source: source, translation: translation, finishing: false)
        guard let window, !window.isVisible, let png = snapshot(window) else {
            throw CocoaError(.fileWriteUnknown)
        }
        try png.write(to: folder.appendingPathComponent("\(name)-\(suffix).png"))
    }
}

@MainActor
private struct PanelTests {
    private let panel = Bubble()
    private(set) var failures = 0

    private mutating func check(_ condition: Bool, _ description: String) {
        guard !condition else { return }
        failures += 1
        fputs("FAIL: \(description)\n", stderr)
    }

    // Attach each view to an unordered panel so it inherits the window appearance.
    private func host<V: View>(_ view: V) -> NSHostingView<V> {
        let host = NSHostingView(rootView: view)
        panel.contentView = host
        panel.setContentSize(host.fittingSize)
        host.layoutSubtreeIfNeeded()
        return host
    }

    private func card(
        original: String, translation: String, note: String = "",
        width: CGFloat, limit: CGFloat
    ) -> Card {
        Card(
            title: "Translation", original: original, bodyText: translation, note: note,
            close: {}, width: width, limit: limit)
    }

    private mutating func checkCards(in appearance: NSAppearance.Name) {
        let label = appearance.rawValue
        let original = "Commit the transaction."
        let translation = "Save these changes."
        let passage = String(repeating: "Commit the transaction and record the changes. ", count: 100)
        let longTranslation = String(repeating: "Save the changes and record the transaction. ", count: 100)
        let link = "https://example.org/" + String(repeating: "commit-revision", count: 50)
        let emoji = "👩🏽‍💻 🇨🇳 🐈‍⬛ 🧑‍🚀"
        let examples = [
            (name: "short text", original: original, translation: translation, note: "", expands: false),
            (name: "long passage", original: passage, translation: longTranslation, note: "", expands: true),
            (name: "long link", original: original, translation: translation, note: link, expands: true),
            (name: "emoji", original: emoji, translation: "Engineer 🌏 Rocket 🚀", note: "", expands: false),
            (
                name: "long emoji sequence", original: emoji,
                translation: String(repeating: emoji, count: 50), note: "", expands: true
            ),
        ]

        for width: CGFloat in [180, 288, 360, 460] {
            for limit: CGFloat in [100, 240, 420] {
                let shortHeight = host(
                    card(
                        original: original, translation: translation,
                        width: width, limit: limit)
                ).bounds.height
                for example in examples {
                    let view = host(
                        card(
                            original: example.original, translation: example.translation,
                            note: example.note, width: width, limit: limit))
                    let size = view.bounds.size
                    let context = "\(label), \(example.name), \(width) × \(limit)"
                    check(abs(size.width - width) <= 1, "\(context) has unexpected width \(size.width)")
                    check(
                        size.height > 0 && size.height <= limit + 1,
                        "\(context) has height \(size.height) outside the available space")
                    if limit == 420 && example.expands {
                        check(size.height > shortHeight + 60, "\(context) did not expand for its content")
                    }
                }
                if limit == 420 {
                    check(shortHeight < 160, "\(label), short translation took \(shortHeight) points")
                }
            }
        }
    }

    private mutating func checkReport(in appearance: NSAppearance.Name) {
        let label = appearance.rawValue
        let short = host(Report(text: "Text not inserted", width: 180)).bounds.size
        let long = host(
            Report(
                text: String(repeating: "Text wasn’t inserted. Copy it from the PP menu. ", count: 100),
                width: 180)
        ).bounds.size
        check(
            short.height > 0 && long.height >= short.height + 12,
            "\(label), long report did not wrap: short \(short), long \(long)")
        check(
            long.height <= 90 && long.width <= 181,
            "\(label), long report exceeded its bounds: \(long)")
    }

    private mutating func checkPlacement() {
        let size = NSSize(width: 180, height: 100)
        let area = NSRect(x: -900, y: 380, width: 640, height: 440)
        for x in [area.minX, area.maxX] {
            for y in [area.minY, area.maxY] {
                let anchor = NSPoint(x: x, y: y)
                let frame = Bubble.placement(size, at: anchor, in: area)
                check(area.contains(frame) && frame.size == size, "corner \(anchor) produced \(frame)")
                if x == area.minX {
                    check(abs(frame.minX - x) <= 1, "left corner should stay against the left edge")
                } else {
                    check(abs(frame.maxX - x) <= 1, "right corner should stay against the right edge")
                }
                if y == area.minY {
                    check(frame.minY > y, "bottom corner should open above the anchor")
                } else {
                    check(frame.maxY < y, "top corner should open below the anchor")
                }
            }
        }
    }

    private mutating func checkWindows() {
        var closed: [UInt64] = []
        let deck = CardDeck(present: { _ in }, dismissed: { closed.append($0) })
        let point = NSPoint(x: 400, y: 400)
        func open(_ id: UInt64, loading: Bool = false) -> Bubble {
            deck.show(
                CardContent(
                    id: id, title: localizedText("Translation"), original: "Hello", body: loading ? "" : "你好",
                    note: "", loading: loading), at: point)
        }
        let first = open(1)
        check(first.contentView?.acceptsFirstMouse(for: nil) == true, "inactive panel must accept pin click")
        first.state.togglePin?()
        let second = open(2)
        check(deck.count == 2 && deck.transient == 2, "new lookup replaced a pinned card")
        check(first.frame.origin != second.frame.origin, "new result covers the pinned card")
        deck.dismissOutside(second)
        check(deck.transient == 2, "pin click removed its own window")
        second.state.togglePin?()
        check(deck.transient == nil && deck.count == 2, "two pins must coexist")
        _ = open(3)
        _ = open(4)
        check(closed == [3] && deck.count == 3, "only replace the transient card")
        first.state.togglePin?()
        check(deck.transient == 1 && closed == [3, 4], "unpin must replace previous transient")
        deck.dismissOutside(nil)
        check(deck.count == 1 && closed == [3, 4, 1], "outside click must keep pinned results")
        (second.contentView as? NSHostingView<Card>)?.rootView.close()
        deck.close(2)
        check(deck.count == 0 && closed == [3, 4, 1, 2], "close pinned card exactly once")
        let pending = open(6, loading: true)
        deck.togglePin(6)
        let completed = open(7)
        check(deck.count == 2 && pending.state.pinned, "pending pinned card lost when a translation arrived")
        deck.hide()
        deck.hide()
        check(
            deck.count == 0 && deck.transient == nil && closed.dropFirst(4).sorted() == [6, 7],
            "dismiss all once")
        check(pending.contentView == nil && completed.contentView == nil, "close all retained a card host")
        check(!first.isVisible && !second.isVisible, "offscreen panels became visible")
    }

    private mutating func checkDictationPanel() {
        var presented: NSPanel?
        var submissions = 0
        let dictation = DictationPanel(present: { presented = $0 }, onFinish: { submissions += 1 })
        dictation.show(source: "The first words.", translation: nil, finishing: false)
        guard let window = presented, let content = window.contentView else {
            check(false, "dictation did not present a window")
            return
        }
        content.layoutSubtreeIfNeeded()
        check(window.styleMask.contains(.nonactivatingPanel), "dictation window activates its app")
        check(!window.canBecomeKey && !window.canBecomeMain, "dictation window can take the input focus")
        check(!window.hidesOnDeactivate, "dictation window dismisses on blur")
        let buttons = descendants(in: content).compactMap { $0 as? NSButton }
        guard buttons.count == 1, let finish = buttons.first else {
            check(false, "dictation must have a single X button")
            return
        }
        check(
            finish.accessibilityLabel() == localizedText("Insert and End Dictation"),
            "X does not explain what it does")
        check(finish.acceptsFirstMouse(for: nil), "X does not accept a click while PP is inactive")
        let before = window.frame
        let longSource = String(repeating: "There is more to say about this update. ", count: 200)
        let longTranslation = String(repeating: "这次更新还有更多内容。", count: 200)
        dictation.show(source: longSource, translation: longTranslation, finishing: false)
        check(presented === window, "live updates must keep the dictation window")
        check(window.frame.height > before.height, "the long transcript has no room to read")
        check(window.frame.height <= 460, "long dictation must scroll within a bounded window")
        check(window.frame.maxY == before.maxY, "live updates moved the top edge of the window")
        dictation.show(source: "The first words.", translation: "", finishing: true)
        content.layoutSubtreeIfNeeded()
        check(!finish.isEnabled, "finishing dictation can be submitted again")
        dictation.show(source: "The first words.", translation: nil, finishing: false)
        content.layoutSubtreeIfNeeded()
        finish.performClick(nil)
        finish.performClick(nil)
        check(submissions == 1, "dictation X must request insertion once")
        dictation.hide()
        check(window.contentView == nil, "closed dictation kept the transcript loaded")
    }

    private func descendants(in view: NSView) -> [NSView] {
        view.subviews.flatMap { [$0] + descendants(in: $0) }
    }

    private mutating func checkUpdates() {
        let deck = CardDeck(present: { _ in }, dismissed: { _ in })
        let point = NSPoint(x: 400, y: 600)
        func show(_ original: String, _ body: String = "", loading: Bool = true) -> Bubble {
            deck.show(
                CardContent(
                    id: 5, title: localizedText("Translation"), original: original,
                    body: body, note: "Definition", loading: loading), at: point)
        }
        let bubble = show("one\ntwo")
        guard let host = bubble.contentView as? NSHostingView<Card> else {
            check(false, "missing card")
            return
        }
        check(!host.rootView.canExpand, "two lines fit")
        let compact = bubble.frame.height
        check(compact > 100 && bubble.frame.width == 360, "loading panel has no usable frame")
        _ = show("one\ntwo", "你好", loading: false)
        check(abs(bubble.frame.height - compact) <= 3, "loading placeholder shifts the definition")
        _ = show("one\ntwo", loading: false)
        check(host.rootView.copyText == "Definition", "dictionary fallback lost its copy action")
        let source = String(repeating: "A long source line. ", count: 100)
        _ = show(source)
        check(host.rootView.canExpand && bubble.frame.height < 260, "long original must start folded")
        deck.togglePin(5)
        bubble.setFrameOrigin(NSPoint(x: 180, y: 360))
        let before = bubble.frame
        bubble.state.toggleOriginal()
        check(bubble.frame.height > before.height + 60, "expansion did not resize the panel")
        let expanded = bubble.frame
        let updated = show(source, "Result", loading: false)
        check(updated === bubble && updated.contentView === host, "refresh replaced scroll container")
        check(updated.state.expanded && updated.state.pinned, "refresh lost expansion or pin")
        check(
            updated.frame.minX == expanded.minX && updated.frame.maxY == expanded.maxY,
            "refresh moved the dragged panel")
        check(host.rootView.copyText == "Result", "copy prefers translation")
        deck.hide()
    }

    private mutating func checkSettingsAndAbout() {
        let preferences = Preferences(initialPage: .updates)
        let about = About()
        var settingsWindow: NSWindow?
        var aboutWindow: NSWindow?
        var actions: [String] = []
        let preferencesPresent: @MainActor (NSWindow) -> Void = { settingsWindow = $0 }
        let aboutPresent: @MainActor (NSWindow) -> Void = { aboutWindow = $0 }
        let send: (String) -> Void = { actions.append($0) }
        preferences.update(
            settingsJSON(frequency: "daily"), mode: "show", present: preferencesPresent, send: send)
        guard let settingsWindow else {
            check(false, "settings did not create a window")
            return
        }
        let daily = snapshot(settingsWindow)
        preferences.update(
            settingsJSON(frequency: "manual"), mode: "show", present: preferencesPresent, send: send)
        let manual = snapshot(settingsWindow)
        check(
            daily != nil && manual != nil && daily != manual,
            "automatic and manual settings rendered identically")

        var settingsImages = Set<Data>()
        for page in PreferencesPage.allCases {
            var window: NSWindow?
            let settings = Preferences(initialPage: page)
            settings.update(
                settingsJSON(frequency: "daily"), mode: "show", present: { window = $0 },
                send: page == .dictionaries ? { _ in } : send)
            guard let window, let png = snapshot(window) else {
                check(false, "Settings did not render \(page)")
                continue
            }
            check(!window.isVisible, "\(page) became visible")
            settingsImages.insert(png)
            if page == .general {
                settings.update(
                    settingsJSON(frequency: "daily", clipboardShortcut: ""), mode: "show",
                    present: { _ in }, send: send)
                let unset = snapshot(window)
                check(unset != nil && unset != png, "clipboard shortcut did not show its unassigned state")
            }
            if page == .translation {
                settings.update(
                    settingsJSON(frequency: "daily", target: "fr"), mode: "show", present: { _ in },
                    send: send)
                check(
                    snapshot(window) != png, "fixed-language and language-rule settings rendered identically")
            }
        }
        check(settingsImages.count == PreferencesPage.allCases.count, "Settings pages rendered identically")

        let titles = [
            "en": ("Settings", "About PP"), "zh-Hans": ("设置", "关于 PP"),
            "zh-Hant": ("設定", "關於 PP"), "es": ("Ajustes", "Acerca de PP"),
            "fr": ("Réglages", "À propos de PP"),
        ]
        check(
            settingsWindow.title == (titles[I18n.code]?.0 ?? localizedText("Settings")),
            "settings title did not use \(I18n.code)")
        let phases: [(String, String, Bool)] = [
            ("unchecked", localizedText("No checks yet"), true),
            ("checking", localizedText("Checking for Updates…"), true),
            ("available", localizedText("PP %@ is available", "0.1.3 · 11.6 MB"), true),
            ("fetching", localizedText("Downloading · %@", "42%"), true),
            ("ready", localizedText("PP %@ is ready to install", "0.1.3"), true),
            ("ready", localizedText("PP %@ is ready to install", "0.1.3"), false),
            ("installing", localizedText("Installing Update…"), true),
            (
                "idle",
                localizedText(
                    "PP cannot create update files in the installation folder. Check write access and free space, then try again."
                ), true
            ),
        ]
        var images = Set<Data>()
        var firstAboutWindow: NSWindow?
        func aboutJSON(
            phase: String, status: String, canInstall: Bool, packs: [[String: String]]? = nil
        ) -> String {
            var info: [String: Any] = [
                "version": "0.1.2", "phase": phase,
                "status": status,
                "notesVersion": "0.1.3", "notes": "### New features\n- Translation rules\n- Appearance",
                "canInstall": canInstall, "error": phase == "idle", "percent": 42, "last": 1_798_000_000,
            ]
            info["packs"] = packs
            return String(decoding: try! JSONSerialization.data(withJSONObject: info), as: UTF8.self)
        }
        for (phase, status, canInstall) in phases {
            let json = aboutJSON(phase: phase, status: status, canInstall: canInstall)
            about.update(json, mode: "show", present: aboutPresent, send: send)
            guard let window = aboutWindow, let png = snapshot(window) else {
                check(false, "About did not render \(phase)")
                continue
            }
            if firstAboutWindow == nil { firstAboutWindow = window }
            check(window === firstAboutWindow, "About replaced its window during \(phase)")
            check(
                window.title == (titles[I18n.code]?.1 ?? localizedText("About PP")),
                "About title did not use \(I18n.code)")
            check(window.contentView?.bounds.width == 456, "About width changed: \(phase)")
            check(!window.isVisible, "About window became visible")
            images.insert(png)
        }
        check(images.count == phases.count, "About rendered different updater states identically")
        if let window = aboutWindow {
            let appStatus = localizedText("PP %@ Is Up to Date", "0.1.2")
            let withoutPacks = aboutJSON(phase: "idle", status: appStatus, canInstall: true, packs: [])
            about.update(withoutPacks, mode: "show", present: aboutPresent, send: send)
            let withoutPacksImage = snapshot(window)
            let heightWithoutPacks = window.contentView?.bounds.height ?? 0
            let packStates = [
                ("idle", localizedText("No checks yet")),
                ("available", localizedText("Update available · %@", "20 MB")),
                ("fetching", localizedText("Downloading · %@", "42%")),
                ("checking", localizedText("Checking for Updates…")),
                ("current", localizedText("Resources up to date")),
                ("failed", localizedText("Resource update failed. Try again.")),
                ("installed", localizedText("Resources updated")),
            ]
            var packImages = Set<Data>()
            for (phase, status) in packStates {
                let withPacks = aboutJSON(
                    phase: "idle", status: appStatus, canInstall: true,
                    packs: [["kind": "model", "phase": phase, "status": status]])
                about.update(
                    withPacks, mode: "",
                    present: { _ in
                        preconditionFailure("A background pack update presented About")
                    }, send: send)
                check(snapshot(window) == withoutPacksImage, "A background update changed hidden About")
                about.update(withPacks, mode: "show", present: aboutPresent, send: send)
                guard let png = snapshot(window) else {
                    check(false, "About did not render the pack phase \(phase)")
                    continue
                }
                packImages.insert(png)
                check(aboutWindow === firstAboutWindow, "Pack state replaced the About window")
                check(window.contentView?.bounds.width == 456, "Pack state changed About width")
                check(
                    (window.contentView?.bounds.height ?? 0) > heightWithoutPacks,
                    "About omitted the model row during \(phase)")
                check(!window.isVisible, "A pack phase made the About window visible")
                about.update(withoutPacks, mode: "show", present: aboutPresent, send: send)
                _ = snapshot(window)
            }
            check(packImages.count == packStates.count, "About rendered different pack states identically")
        }
        check(
            !settingsWindow.isVisible && actions.isEmpty,
            "rendering Settings or About triggered a user action")

        var windows = [settingsWindow, panel]
        if let aboutWindow { windows.append(aboutWindow) }
        for (appearance, expected) in [(AppAppearance.light, NSAppearance.Name.aqua), (.dark, .darkAqua)] {
            appearance.apply()
            check(NSApp.appearance?.name == expected, "app did not switch to \(appearance.rawValue)")
            for window in windows {
                check(
                    window.effectiveAppearance.bestMatch(from: [.aqua, .darkAqua]) == expected,
                    "\(window.title) did not inherit \(appearance.rawValue)")
            }
        }
        AppAppearance.system.apply()
        check(NSApp.appearance == nil, "Follow System did not clear the appearance override")
    }

    private mutating func checkDictionaries() {
        let preferences = Preferences(initialPage: .dictionaries)
        var settingsWindow: NSWindow?
        var actions: [String] = []
        preferences.update(
            settingsJSON(frequency: "daily"), mode: "show",
            present: { settingsWindow = $0 }, send: { actions.append($0) })
        check(actions == ["dictionary.list"], "opening Dictionaries did not request the list once")
        guard let window = settingsWindow else {
            check(false, "Dictionaries did not open in Settings")
            return
        }
        var images = Set<Data>()
        for state in ["available", "downloading", "installed", "failed"] {
            preferences.updateDictionaries(
                """
                [{"code":"zh","state":"bundled"},{"code":"fr","state":"\(state)"}]
                """)
            guard let image = snapshot(window) else {
                check(false, "Dictionaries did not render \(state)")
                continue
            }
            images.insert(image)
        }
        check(images.count == 4, "Dictionaries rendered different download states identically")
        preferences.updateDictionaries(#"[{"code":"fr","state":"available"}]"#)
        let unknownSize = snapshot(window)
        preferences.updateDictionaries(#"[{"code":"fr","state":"available","size":14876321}]"#)
        let knownSize = snapshot(window)
        check(knownSize != nil && unknownSize != knownSize, "Dictionaries did not show the download size")
        check(!window.isVisible, "dictionary updates opened Settings")
        check(actions == ["dictionary.list"], "dictionary updates triggered another user action")
    }

    mutating func run() {
        checkSettingsAndAbout()
        checkDictionaries()
        let icons = [false, true].flatMap { translated in
            [false, true].map { NSImage.pipi(translated: translated, recording: $0) }
        }
        check(
            icons.allSatisfy { $0.isTemplate && $0.size == NSSize(width: 24, height: 18) },
            "status icons must not shift the menu")
        check(Set(icons.compactMap { $0.tiffRepresentation }).count == 4, "four distinct dictation states")
        checkUpdates()
        checkWindows()
        checkDictationPanel()
        for appearance: NSAppearance.Name in [.aqua, .darkAqua] {
            panel.appearance = NSAppearance(named: appearance)
            let view = host(Report(text: "Local translation"))
            check(
                view.effectiveAppearance.bestMatch(from: [.aqua, .darkAqua]) == appearance,
                "the hosted view did not inherit \(appearance.rawValue)")
            checkCards(in: appearance)
            checkReport(in: appearance)
        }
        let state = CardState()
        check(state.shouldDismiss(inside: false) && !state.shouldDismiss(inside: true), "outside click")
        state.pinned = true
        check(!state.shouldDismiss(inside: false), "pinned card dismissed")
        let pinned = Card(
            title: "Translation", original: "resilience", bodyText: "Recovery", note: "", close: {},
            width: 180, limit: 100, state: state)
        check(host(pinned).bounds.width <= 181, "pin controls exceed narrow card")
        let end = ScrollMetrics(height: 1200, offset: 900, viewport: 300)
        check(end.thumb >= 22 && end.top + end.thumb == 296, "thumb alignment")
        check(ScrollMetrics(height: 199, viewport: 200).range == 0, "short content indicator")
        checkPlacement()
        check(panel.styleMask.contains(.nonactivatingPanel), "bubble does not use a nonactivating panel")
        check(!panel.canBecomeKey && !panel.canBecomeMain, "bubble can claim keyboard focus")
        check(!panel.isVisible, "the test panel became visible")
    }
}

MainActor.assumeIsolated {
    _ = NSApplication.shared
    if let icon = Bundle.main.url(forResource: "PP", withExtension: "png") {
        NSApp.applicationIconImage = NSImage(contentsOf: icon)
    }
    if let screenshotFlag = CommandLine.arguments.firstIndex(of: "--screenshots") {
        let path = CommandLine.arguments[screenshotFlag + 1]
        try! captureSettings(in: path)
        try! captureDictation(in: path)
        exit(0)
    }
    var tests = PanelTests()
    guard I18n.code == I18n.override else {
        fputs("FAIL: unsupported interface language \(I18n.override ?? "unknown").\n", stderr)
        exit(1)
    }
    tests.run()
    if tests.failures > 0 {
        fputs("\(tests.failures) PP panel checks failed.\n", stderr)
        exit(1)
    }
    print("PP window and card checks passed for \(I18n.code).")
}
