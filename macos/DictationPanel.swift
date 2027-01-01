import AppKit
import SwiftUI

@MainActor final class DictationPanel {
    private let window = DictationWindow()
    private let present: @MainActor (NSPanel) -> Void
    private let onFinish: () -> Void
    private var finishing = false
    private var submitted = false

    init(
        present: @escaping @MainActor (NSPanel) -> Void = { $0.orderFrontRegardless() },
        onFinish: @escaping () -> Void
    ) {
        self.present = present
        self.onFinish = onFinish
    }

    func show(source: String, translation: String?, finishing: Bool) {
        let existing = window.contentView as? DictationHost
        let anchor =
            existing == nil ? NSEvent.mouseLocation : NSPoint(x: window.frame.midX, y: window.frame.midY)
        guard let screen = NSScreen.screens.first(where: { $0.frame.contains(anchor) }) ?? NSScreen.main
        else {
            return
        }
        let area = screen.visibleFrame.insetBy(dx: 16, dy: 16)
        self.finishing = finishing
        let card = DictationCard(
            source: source, translation: translation, finishing: finishing,
            canFinish: !finishing && !submitted,
            width: min(400, area.width), bodyLimit: min(350, area.height * 0.45),
            onFinish: { [weak self] in self?.finish() })
        let size: NSSize
        if let existing {
            existing.rootView = card
            // Measure without replacing the mounted scroll views or their current positions.
            size = NSHostingView(rootView: card).fittingSize
        } else {
            let host = DictationHost(rootView: card)
            host.sizingOptions = [.intrinsicContentSize]
            size = host.fittingSize
            window.contentView = host
        }
        let right = existing == nil ? area.maxX : window.frame.maxX
        let top = existing == nil ? area.maxY : window.frame.maxY
        window.setFrame(
            NSRect(
                x: min(max(right - size.width, area.minX), area.maxX - size.width),
                y: min(max(top - size.height, area.minY), area.maxY - size.height),
                width: size.width, height: size.height),
            display: true)
        if existing == nil { present(window) }
    }

    func hide() {
        window.orderOut(nil)
        window.contentView = nil
        submitted = false
    }

    private func finish() {
        guard window.contentView != nil, !finishing, !submitted else { return }
        submitted = true
        onFinish()
    }
}

@MainActor private final class DictationWindow: NSPanel {
    init() {
        super.init(
            contentRect: .zero, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered,
            defer: false)
        level = .floating
        collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]
        isFloatingPanel = true
        isOpaque = false
        backgroundColor = .clear
        hasShadow = true
        isReleasedWhenClosed = false
        hidesOnDeactivate = false
    }

    override var canBecomeKey: Bool { false }
    override var canBecomeMain: Bool { false }
}

@MainActor private final class DictationHost: NSHostingView<DictationCard> {
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
}

private struct DictationCard: View {
    let source: String
    let translation: String?
    let finishing: Bool
    let canFinish: Bool
    let width: CGFloat
    let bodyLimit: CGFloat
    let onFinish: () -> Void

    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    private var transcript: some View {
        VStack(alignment: .leading, spacing: 10) {
            let limit = translation == nil ? bodyLimit : (bodyLimit - 35) / 2
            if !source.isEmpty || !finishing {
                passage(
                    source.isEmpty ? localizedText("Listening · Press F5 to stop") : source,
                    font: .system(size: 15), color: source.isEmpty ? .secondary : .primary, limit: limit)
            }
            if let translation {
                Divider()
                VStack(alignment: .leading, spacing: 5) {
                    Text(localizedText("Translation"))
                        .font(.system(size: 11, weight: .semibold)).foregroundStyle(.secondary)
                        .accessibilityAddTraits(.isHeader)
                    passage(
                        translation.isEmpty ? localizedText("Translating…") : translation,
                        font: .system(size: 15, weight: .medium),
                        color: translation.isEmpty ? .secondary : .primary, limit: limit)
                }
            }
        }
        .padding(.horizontal, 18).padding(.bottom, 17)
    }

    private func passage(_ text: String, font: Font, color: Color, limit: CGFloat) -> some View {
        let lines = Text(verbatim: text).font(font).foregroundStyle(color).lineSpacing(4)
            .fixedSize(horizontal: false, vertical: true).frame(maxWidth: .infinity, alignment: .leading)
        return ViewThatFits(in: .vertical) {
            lines
            ScrollView { lines.padding(.trailing, 8) }
                .defaultScrollAnchor(.bottom, for: .initialOffset)
                .defaultScrollAnchor(.bottom, for: .sizeChanges)
                .frame(height: limit)
        }.frame(maxHeight: limit, alignment: .top)
    }

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: 6) {
                HStack(spacing: 7) {
                    Image(systemName: "waveform")
                        .symbolEffect(
                            .variableColor.iterative.reversing, isActive: !finishing && !reduceMotion
                        )
                        .foregroundStyle(finishing ? Color.secondary : Color.accentColor)
                        .accessibilityHidden(true)
                    Text(localizedText(finishing ? "Finishing dictation…" : "Dictation"))
                        .font(.system(size: 12, weight: .semibold)).foregroundStyle(.secondary)
                        .lineLimit(1).accessibilityAddTraits(.isHeader)
                    Spacer(minLength: 4)
                }.frame(height: 46).contentShape(Rectangle()).gesture(WindowDragGesture())
                DictationFinishButton(enabled: canFinish, onFinish: onFinish).frame(width: 26, height: 26)
            }.padding(.leading, 18).padding(.trailing, 12)
            transcript
        }
        .frame(width: width).fixedSize(horizontal: false, vertical: true)
        .background(.regularMaterial)
        .clipShape(RoundedRectangle(cornerRadius: 17, style: .continuous))
        .localizedInterface()
        .overlay(RoundedRectangle(cornerRadius: 17, style: .continuous).strokeBorder(.primary.opacity(0.09)))
    }
}

private struct DictationFinishButton: NSViewRepresentable {
    let enabled: Bool
    let onFinish: () -> Void

    func makeNSView(context: Context) -> Button {
        let button = Button()
        button.target = button
        button.action = #selector(Button.finish)
        button.isBordered = false
        button.imagePosition = .imageOnly
        button.image = NSImage(systemSymbolName: "xmark", accessibilityDescription: nil)?
            .withSymbolConfiguration(.init(pointSize: 12, weight: .regular))
        button.contentTintColor = .secondaryLabelColor
        return button
    }

    func updateNSView(_ button: Button, context: Context) {
        let label = localizedText("Insert and End Dictation")
        button.setAccessibilityLabel(label)
        button.toolTip = label
        button.isEnabled = enabled
        button.onFinish = onFinish
    }

    final class Button: NSButton {
        var onFinish: (() -> Void)?

        override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

        @objc func finish() {
            isEnabled = false
            onFinish?()
        }
    }
}
