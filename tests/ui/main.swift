import AppKit
import SwiftUI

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
        func open(_ id: UInt64) -> Bubble {
            deck.show(
                CardContent(
                    id: id, title: "Translation", original: "Hello", body: "你好",
                    note: "", loading: false), at: point)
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
        _ = open(6)
        deck.togglePin(6)
        _ = open(7)
        deck.hide()
        check(deck.count == 0 && closed.suffix(2).sorted() == [6, 7], "dismiss all once")
        check(!first.isVisible && !second.isVisible, "offscreen panels became visible")
    }

    private mutating func checkUpdates() {
        let deck = CardDeck(present: { _ in }, dismissed: { _ in })
        let point = NSPoint(x: 400, y: 600)
        func show(_ original: String, _ body: String = "", loading: Bool = true) -> Bubble {
            deck.show(
                CardContent(
                    id: 5, title: "Translation", original: original,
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

    mutating func run() {
        let icons = [false, true].flatMap { translated in
            [false, true].map { NSImage.pipi(translated: translated, recording: $0) }
        }
        check(
            icons.allSatisfy { $0.isTemplate && $0.size == NSSize(width: 24, height: 18) },
            "status icons must not shift the menu")
        check(Set(icons.compactMap { $0.tiffRepresentation }).count == 4, "four distinct dictation states")
        checkUpdates()
        checkWindows()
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
        let entry = DictionaryLayout.format("word | noun ① (of people) 适应能力 shìyìng nénglì ② recovery")
        check(
            entry.contains("|\nnoun\n①") && entry.contains("\n②") && entry.contains("\n　适应能力 shìyìng nénglì"),
            "flattened dictionary senses")
        check(DictionaryLayout.format("plain") == "plain", "unstructured definition changed")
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
    var tests = PanelTests()
    tests.run()
    if tests.failures > 0 {
        fputs("\(tests.failures) PP panel checks failed.\n", stderr)
        exit(1)
    }
    print("PP panel checks passed.")
}
