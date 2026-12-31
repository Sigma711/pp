import AppKit
import SwiftUI

@MainActor final class CardState: ObservableObject {
    @Published var pinned = false
    @Published var hovered = false
    @Published var expanded = false
    var togglePin: (() -> Void)?
    var resize: (() -> Void)?
    func toggleOriginal() {
        expanded.toggle()
        resize?()
    }
    func shouldDismiss(inside: Bool) -> Bool { !inside && !pinned }
}

enum DictionaryLayout {
    static func format(_ text: String) -> String {
        guard text.contains("①") else { return text }
        // Dictionary Services returns flattened headwords, grammar and numbered senses.
        let header = text.replacingOccurrences(
            of: #"\| +(?=noun\b|verb\b|adjective\b|adverb\b)"#, with: "|\n",
            options: .regularExpression)
        return header.replacingOccurrences(
            of: #"[ \t]*([①-⑳]) *"#, with: "\n$1 ", options: .regularExpression
        ).replacingOccurrences(
            of: #"([①-⑳] \([^()\n]+\)) +(?=[\p{Han}])"#,
            with: "$1\n　", options: .regularExpression)
    }
}

struct ScrollMetrics: Equatable {
    var height: CGFloat = 0
    var offset: CGFloat = 0
    var viewport: CGFloat = 0
    var range: CGFloat { max(0, height - viewport) }
    var track: CGFloat { max(0, viewport - 8) }
    var thumb: CGFloat { min(track, max(22, track * viewport / max(1, height))) }
    var travel: CGFloat { max(0, track - thumb) }
    var top: CGFloat { 4 + travel * min(1, max(0, offset / max(1, range))) }
}

private struct ScrollingText<Content: View>: View {
    let content: Content
    let hovered: Bool
    @MainActor private final class Model: ObservableObject {
        @Published var metrics = ScrollMetrics()
        @Published var position = ScrollPosition(edge: .top)
        @Published var dragStart: CGFloat?
    }
    @StateObject private var model = Model()

    var body: some View {
        let metrics = model.metrics
        ScrollView(.vertical) { content }
            .scrollPosition($model.position)
            .scrollIndicators(.hidden)
            .onScrollGeometryChange(for: ScrollMetrics.self) { g in
                ScrollMetrics(
                    height: g.contentSize.height, offset: g.contentOffset.y,
                    viewport: g.containerSize.height)
            } action: { _, value in
                model.metrics = value
            }
            .overlay(alignment: .topTrailing) {
                if metrics.range > 0 {
                    Capsule().fill(.primary.opacity(0.36))
                        .frame(width: 4, height: metrics.thumb)
                        .frame(width: 14)
                        .contentShape(Rectangle())
                        .gesture(
                            DragGesture(minimumDistance: 1, coordinateSpace: .global)
                                .onChanged { event in
                                    let start = model.dragStart ?? metrics.offset
                                    model.dragStart = start
                                    let delta =
                                        event.translation.height * metrics.range / max(1, metrics.travel)
                                    model.position.scrollTo(y: min(metrics.range, max(0, start + delta)))
                                }
                                .onEnded { _ in model.dragStart = nil }
                        )
                        .offset(y: metrics.top)
                        .opacity(hovered || model.dragStart != nil ? 1 : 0)
                        .animation(.easeOut(duration: 0.13), value: hovered)
                        .accessibilityHidden(true)
                }
            }
    }
}

struct Card: View {
    let title: String
    let original: String
    let bodyText: String
    let note: String
    let close: () -> Void
    var width: CGFloat = 360
    var limit: CGFloat = 380
    @ObservedObject var state = CardState()

    var loading = false
    var canExpand = false
    var copyText: String { bodyText.isEmpty ? note : bodyText }

    private func source(lines: Int?) -> some View {
        Text(verbatim: original).font(.system(size: 13)).foregroundStyle(.secondary)
            .lineSpacing(3).lineLimit(lines)
            .fixedSize(horizontal: false, vertical: true)
    }

    func sourceOverflows() -> Bool {
        func height(_ lines: Int) -> CGFloat {
            NSHostingView(rootView: source(lines: lines).frame(width: width - 36)).fittingSize.height
        }
        return height(3) > height(2)
    }

    private var content: some View {
        VStack(alignment: .leading, spacing: 10) {
            if !original.isEmpty {
                VStack(alignment: .leading, spacing: 4) {
                    source(lines: state.expanded ? nil : 2)
                    if canExpand {
                        Button(action: state.toggleOriginal) {
                            Label(
                                T(state.expanded ? "Collapse Original" : "Expand Original"),
                                systemImage: state.expanded ? "chevron.up" : "chevron.down")
                        }.font(.system(size: 12)).buttonStyle(.link)
                    }
                }
            }
            if loading || !bodyText.isEmpty {
                Text(verbatim: loading ? T("Translating…") : bodyText)
                    .font(.system(size: 17, weight: .medium))
                    .foregroundStyle(loading ? Color.secondary : Color.primary)
            }
            if !note.isEmpty {
                Divider()
                Text(verbatim: note).font(.system(size: 13)).foregroundStyle(
                    .secondary)
            }
        }
        .lineSpacing(3).textSelection(.enabled)
        .frame(maxWidth: .infinity, alignment: .leading)
        .fixedSize(horizontal: false, vertical: true)
        .padding(.horizontal, 18).padding(.bottom, 17)
    }

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: 6) {
                HStack(spacing: 6) {
                    Image(systemName: "book.closed.fill")
                        .foregroundStyle(Color(red: 0.52, green: 0.56, blue: 0.33))
                    Text(title).font(.system(size: 12, weight: .semibold)).foregroundStyle(.secondary)
                        .lineLimit(1).truncationMode(.tail).help(title)
                    Spacer(minLength: 4)
                }.frame(height: 46).contentShape(Rectangle()).gesture(WindowDragGesture())
                if !copyText.isEmpty {
                    Button {
                        NSPasteboard.general.clearContents()
                        _ = NSPasteboard.general.setString(copyText, forType: .string)
                    } label: {
                        Image(systemName: "doc.on.doc").frame(width: 26, height: 26).contentShape(Rectangle())
                    }.help(T("Copy")).accessibilityLabel(T("Copy"))
                }
                Button {
                    state.togglePin?()
                } label: {
                    Image(systemName: state.pinned ? "pin.fill" : "pin")
                        .foregroundStyle(state.pinned ? Color.accentColor : Color.secondary)
                        .frame(width: 26, height: 26).contentShape(Rectangle())
                }
                .help(T(state.pinned ? "Unpin" : "Pin"))
                .accessibilityLabel(T(state.pinned ? "Unpin" : "Pin"))
                if state.pinned {
                    Button(action: close) {
                        Image(systemName: "xmark").frame(width: 26, height: 26).contentShape(Rectangle())
                    }.help(T("Close")).accessibilityLabel(T("Close"))
                }
            }.buttonStyle(.plain).foregroundStyle(.secondary)
                .padding(.leading, 18).padding(.trailing, 12).frame(height: 46)
            ViewThatFits(in: .vertical) {
                content
                ScrollingText(content: content, hovered: state.hovered).frame(height: limit - 60).padding(
                    .bottom, 14)
            }.frame(maxHeight: limit - 46, alignment: .top)
        }
        .onHover { state.hovered = $0 }
        .frame(width: width).fixedSize(horizontal: false, vertical: true)
        .background(.regularMaterial)
        .clipShape(RoundedRectangle(cornerRadius: 17, style: .continuous))
        .overlay(RoundedRectangle(cornerRadius: 17, style: .continuous).strokeBorder(.primary.opacity(0.09)))
    }
}

struct Report: View {
    let text: String
    var width: CGFloat = 320
    var information = false
    var body: some View {
        HStack(spacing: 9) {
            Image(systemName: information ? "arrow.down.circle.fill" : "exclamationmark.circle.fill")
                .foregroundStyle(information ? Color.accentColor : Color.orange)
            Text(verbatim: text).font(.system(size: 13, weight: .medium)).lineLimit(3)
                .fixedSize(horizontal: false, vertical: true).lineSpacing(2)
        }.padding(.horizontal, 15).padding(.vertical, 11).frame(
            width: min(
                width,
                ceil(
                    (text as NSString).size(withAttributes: [
                        .font: NSFont.systemFont(ofSize: 13, weight: .medium)
                    ]).width) + 65)
        )
        .fixedSize(horizontal: false, vertical: true)
        .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 14))
    }
}

@MainActor private final class CardHost: NSHostingView<Card> {
    // The lookup panel intentionally leaves the source application active.
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
}

@MainActor final class Bubble: NSPanel {
    private var dismissal: Task<Void, Never>?
    init() {
        super.init(
            contentRect: .zero, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered,
            defer: false)
        level = .popUpMenu
        collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .transient]
        isFloatingPanel = true
        isOpaque = false
        backgroundColor = .clear
        hasShadow = true
        isReleasedWhenClosed = false
        hidesOnDeactivate = false
    }

    static func placement(_ size: NSSize, at point: NSPoint, in area: NSRect) -> NSRect {
        let x = min(max(point.x - 32, area.minX), area.maxX - size.width)
        let below = point.y - 14 - size.height
        let y = below < area.minY && point.y + 14 + size.height <= area.maxY ? point.y + 14 : below
        return NSRect(
            x: x, y: min(max(y, area.minY), area.maxY - size.height), width: size.width, height: size.height)
    }

    let state = CardState()

    func configure(_ card: Card, at point: NSPoint, avoiding frames: [NSRect]) {
        let existing = contentView as? NSHostingView<Card>
        let anchor = existing == nil ? point : NSPoint(x: frame.minX, y: frame.maxY)
        guard
            let display = NSScreen.screens.first(where: { $0.frame.contains(anchor) }) ?? screen
                ?? NSScreen.main
        else { return }
        let area = display.visibleFrame.insetBy(dx: 16, dy: 16)
        guard area.width >= 180, area.height >= 100 else { return }
        var view = card
        view.width = min(area.width, card.original.count > 60 ? 460 : 360)
        view.limit = min(area.height, max(160, min(480, area.height * 0.55)))
        view.canExpand = view.sourceOverflows()
        state.resize = { [weak self] in
            guard let self else { return }
            self.resize(in: self.screen?.visibleFrame.insetBy(dx: 16, dy: 16) ?? area)
        }
        if let existing {
            existing.rootView = view
            resize(in: area)
            return
        }
        let host = CardHost(rootView: view)
        host.sizingOptions = [.intrinsicContentSize]
        let size = host.fittingSize
        contentView = host
        var placement = Self.placement(size, at: point, in: area)
        // Cascade nearby lookups so the previous title bar stays reachable.
        let dx: CGFloat = placement.midX > area.midX ? -32 : 32
        let dy: CGFloat = placement.midY > area.midY ? -40 : 40
        for _ in frames {
            guard
                frames.contains(where: {
                    abs($0.minX - placement.minX) < 30 && abs($0.maxY - placement.maxY) < 38
                })
            else { break }
            placement.origin.x = min(max(placement.minX + dx, area.minX), area.maxX - size.width)
            placement.origin.y = min(max(placement.minY + dy, area.minY), area.maxY - size.height)
        }
        setFrame(placement, display: true)
    }

    private func resize(in area: NSRect) {
        guard let host = contentView as? NSHostingView<Card> else { return }
        // The mounted host can still report the previous layout during a button action.
        // Measure separately so the live scroll view and text selection stay intact.
        let size = NSHostingView(rootView: host.rootView).fittingSize
        let x = min(max(frame.minX, area.minX), area.maxX - size.width)
        let y = min(max(frame.maxY - size.height, area.minY), area.maxY - size.height)
        setFrame(NSRect(origin: NSPoint(x: x, y: y), size: size), display: true)
    }

    func report(_ text: String, near button: NSStatusBarButton?, information: Bool = false) {
        guard let screen = button?.window?.screen ?? NSScreen.main else { return }
        let area = screen.visibleFrame.insetBy(dx: 16, dy: 14)
        let host = NSHostingView(
            rootView: Report(text: text, width: min(320, area.width), information: information))
        let size = host.fittingSize
        let center = button?.window?.frame.midX ?? area.maxX
        let x = min(max(center - size.width / 2, area.minX), area.maxX - size.width)
        dismissal?.cancel()
        ignoresMouseEvents = true
        contentView = host
        setFrame(
            NSRect(x: x, y: area.maxY - size.height, width: size.width, height: size.height), display: true)
        orderFrontRegardless()
        dismissal = Task { [weak self] in
            try? await Task.sleep(for: .seconds(3))
            guard !Task.isCancelled else { return }
            self?.orderOut(nil)
            self?.contentView = nil
        }
    }
}

struct CardContent: Decodable {
    let id: UInt64
    let title: String
    let original: String
    let body: String
    let note: String
    let loading: Bool
}

@MainActor final class CardDeck {
    private var windows: [UInt64: Bubble] = [:]
    private let present: @MainActor (Bubble) -> Void
    private let dismissed: (UInt64) -> Void
    private(set) var transient: UInt64?
    var count: Int { windows.count }

    init(
        present: @escaping @MainActor (Bubble) -> Void = { $0.orderFrontRegardless() },
        dismissed: @escaping (UInt64) -> Void
    ) {
        self.present = present
        self.dismissed = dismissed
    }

    @discardableResult
    func show(_ content: CardContent, at point: NSPoint) -> Bubble {
        let id = content.id
        let existing = windows[id]
        let bubble = existing ?? Bubble()
        if existing == nil {
            if let transient { close(transient) }
            windows[id] = bubble
            transient = id
            bubble.state.togglePin = { [weak self] in self?.togglePin(id) }
        }
        let card = Card(
            title: content.title, original: content.original, bodyText: content.body,
            note: content.note, close: { [weak self] in self?.close(id) }, state: bubble.state,
            loading: content.loading)
        bubble.configure(card, at: point, avoiding: windows.values.filter { $0 !== bubble }.map { $0.frame })
        if existing == nil { present(bubble) }
        return bubble
    }

    func togglePin(_ id: UInt64) {
        guard let bubble = windows[id] else { return }
        bubble.state.pinned.toggle()
        if bubble.state.pinned {
            transient = nil
        } else {
            if let transient { close(transient) }
            transient = id
        }
    }

    func dismissOutside(_ window: NSWindow?) {
        guard let id = transient, let bubble = windows[id],
            bubble.state.shouldDismiss(inside: window === bubble)
        else { return }
        close(id)
    }

    func close(_ id: UInt64) {
        guard let bubble = windows.removeValue(forKey: id) else { return }
        if transient == id { transient = nil }
        bubble.orderOut(nil)
        bubble.contentView = nil
        dismissed(id)
    }

    func hide() {
        for id in Array(windows.keys) { close(id) }
    }
}

extension NSImage {
    @MainActor static func pipi(translated: Bool, recording: Bool) -> NSImage {
        let image = NSImage(size: NSSize(width: 24, height: 18), flipped: true) { _ in
            NSColor.black.set()
            let frame = NSGraphicsContext.current!.cgContext
            frame.translateBy(x: 12, y: 0)
            frame.scaleBy(x: 0.914, y: 1)
            frame.translateBy(x: -14, y: 0)
            func stroke(_ width: CGFloat, _ line: (NSBezierPath) -> Void) {
                let p = NSBezierPath()
                p.lineCapStyle = .round
                p.lineJoinStyle = .round
                p.lineWidth = width
                line(p)
                p.stroke()
            }
            // Mirror the ears, tabby markings and cheeks around the nose.
            for side: CGFloat in [-1, 1] {
                func point(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: 14 + side * x, y: y) }
                stroke(1.25) { p in
                    p.move(to: point(0, 3.55))
                    p.curve(to: point(4.5, 4), controlPoint1: point(1.8, 3.45), controlPoint2: point(3, 3.6))
                    p.line(to: point(9.45, 1.3))
                    p.curve(
                        to: point(8.1, 7), controlPoint1: point(9.6, 3.45), controlPoint2: point(9.1, 5.2))
                    p.curve(
                        to: point(0, 16.35), controlPoint1: point(11.4, 13.3), controlPoint2: point(4.6, 16.4)
                    )
                }
                stroke(1.05) { p in
                    p.move(to: point(3.9, 3.9))
                    p.curve(
                        to: point(2.45, 7.15), controlPoint1: point(3, 4.7), controlPoint2: point(3.45, 5.45))
                    p.move(to: point(1.45, 3.75))
                    p.curve(
                        to: point(0.45, 6.25), controlPoint1: point(1.9, 5.1), controlPoint2: point(0.45, 4.9)
                    )
                    p.move(to: point(8.3, 8.5))
                    p.line(to: point(6.6, 9.35))
                    if !translated && !recording {
                        p.move(to: point(8.65, 10.75))
                        p.line(to: point(6.5, 11.45))
                    }
                }
                let eye = NSBezierPath()
                eye.move(to: point(1.65, 9.35))
                eye.curve(
                    to: point(5.55, 8.55), controlPoint1: point(2.45, 7.8), controlPoint2: point(4.6, 8.35))
                eye.curve(
                    to: point(1.65, 9.35), controlPoint1: point(5.4, 11.6), controlPoint2: point(2.05, 11.75))
                eye.fill()
                if let cg = NSGraphicsContext.current?.cgContext {
                    cg.saveGState()
                    cg.setBlendMode(.clear)
                    cg.fillEllipse(in: CGRect(x: point(3.4, 0).x - 0.8, y: 8.88, width: 0.92, height: 0.92))
                    cg.restoreGState()
                }
                if translated || recording {
                    let reach: CGFloat = translated ? 11.95 : 10.48
                    stroke(0.84) { p in
                        p.move(to: point(5.85, 11.65))
                        p.curve(
                            to: point(reach - 0.2, 10.15), controlPoint1: point(7.55, 10.85),
                            controlPoint2: point(reach - 1.65, 10.25))
                        p.move(to: point(5.6, 12.83))
                        p.curve(
                            to: point(reach, 12.93), controlPoint1: point(7.2, 12.55),
                            controlPoint2: point(reach - 1.5, 12.6))
                        p.move(to: point(5.25, 14))
                        p.curve(
                            to: point(reach - 0.95, translated ? 15.95 : 15.35),
                            controlPoint1: point(7, 14.1),
                            controlPoint2: point(reach - 2.05, translated ? 15.05 : 14.65))
                    }
                }
                if recording {
                    stroke(1.05) { p in
                        p.move(to: point(0, 13.75))
                        p.curve(
                            to: point(2.45, 12.75), controlPoint1: point(1.2, 14.25),
                            controlPoint2: point(2, 13.8))
                    }
                }
            }
            if !recording {
                stroke(1.04) { p in
                    p.move(to: .init(x: 12.62, y: 13.83))
                    p.line(to: .init(x: 15.38, y: 13.83))
                }
            }
            let nose = NSBezierPath()
            nose.move(to: .init(x: 12.65, y: 11.55))
            nose.line(to: .init(x: 15.35, y: 11.55))
            nose.line(to: .init(x: 14, y: 13))
            nose.close()
            nose.fill()
            return true
        }
        image.isTemplate = true
        return image
    }
}
