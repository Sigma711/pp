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

    mutating func run() {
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
