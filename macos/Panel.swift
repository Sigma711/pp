import AppKit
import SwiftUI

struct Card: View {
    let title: String
    let original: String
    let bodyText: String
    let note: String
    let close: () -> Void
    var width: CGFloat = 360
    var limit: CGFloat = 380

    private var content: some View {
        VStack(alignment: .leading, spacing: 10) {
            if !original.isEmpty && (original.count <= 90 || bodyText.isEmpty) {
                Text(verbatim: original).font(.system(size: 13)).foregroundStyle(.secondary)
            }
            if !bodyText.isEmpty {
                Text(verbatim: bodyText).font(.system(size: 17, weight: .medium))
            }
            if original.count > 90 && !bodyText.isEmpty {
                Text(verbatim: original).font(.system(size: 13)).foregroundStyle(.secondary)
            }
            if !note.isEmpty {
                Divider()
                Text(verbatim: note).font(.system(size: 13)).foregroundStyle(.secondary)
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
                Image(systemName: "book.closed.fill")
                    .foregroundStyle(Color(red: 0.52, green: 0.56, blue: 0.33))
                Text(title).font(.system(size: 12, weight: .semibold)).foregroundStyle(.secondary)
                    .lineLimit(1).truncationMode(.tail).help(title)
                Spacer(minLength: 4)
                if !bodyText.isEmpty {
                    Button {
                        NSPasteboard.general.clearContents()
                        _ = NSPasteboard.general.setString(bodyText, forType: .string)
                    } label: {
                        Image(systemName: "doc.on.doc").frame(width: 26, height: 26).contentShape(Rectangle())
                    }.help(T("Copy")).accessibilityLabel(T("Copy"))
                }
                Button(action: close) {
                    Image(systemName: "xmark").frame(width: 26, height: 26).contentShape(Rectangle())
                }.help(T("Close")).accessibilityLabel(T("Close"))
            }.buttonStyle(.plain).foregroundStyle(.secondary)
                .padding(.leading, 18).padding(.trailing, 12).frame(height: 46)
            ViewThatFits(in: .vertical) {
                content
                ScrollView(.vertical) { content }.frame(height: limit - 60).padding(.bottom, 14)
            }.frame(maxHeight: limit - 46, alignment: .top)
        }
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

    func show(_ card: Card, at point: NSPoint) {
        guard let screen = NSScreen.screens.first(where: { $0.frame.contains(point) }) ?? NSScreen.main else {
            return
        }
        let area = screen.visibleFrame.insetBy(dx: 16, dy: 16)
        guard area.width >= 180, area.height >= 100 else { return }
        var view = card
        let preferred: CGFloat = card.original.count > 60 ? 460 : 360
        view.width = min(area.width, preferred)
        view.limit = min(area.height, max(160, min(480, area.height * 0.55)))
        let host = NSHostingView(rootView: view)
        let size = host.fittingSize
        contentView = host
        setFrame(Self.placement(size, at: point, in: area), display: true)
        orderFrontRegardless()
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

extension NSImage {
    @MainActor static func pipi() -> NSImage {
        let image = NSImage(size: NSSize(width: 18, height: 18), flipped: true) { _ in
            NSColor.black.setStroke()
            let outline = NSBezierPath()
            outline.move(to: .init(x: 2, y: 8))
            for (x, y) in [(1.8, 2.6), (6, 5), (9, 4.6), (12, 5), (16.2, 2.6), (16, 8)] {
                outline.line(to: .init(x: x, y: y))
            }
            outline.curve(
                to: .init(x: 2, y: 8), controlPoint1: .init(x: 20, y: 18.3),
                controlPoint2: .init(x: -2, y: 18.3))
            outline.close()
            outline.lineWidth = 1.45
            outline.lineJoinStyle = .round
            outline.stroke()
            NSColor.black.setFill()
            for x in [5.0, 11.0] {
                NSBezierPath(ovalIn: .init(x: x, y: 9, width: 2, height: 2.3)).fill()
            }
            let stripes = NSBezierPath()
            stripes.lineCapStyle = .round
            stripes.lineWidth = 1.2
            for x in [7.0, 9, 11] {
                stripes.move(to: .init(x: x, y: 5))
                stripes.line(to: .init(x: x, y: x == 9 ? 7.2 : 6.4))
            }
            stripes.stroke()
            return true
        }
        image.isTemplate = true
        return image
    }
}
