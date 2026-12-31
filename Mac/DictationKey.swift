import Carbon
import CoreGraphics

struct DictationKey {
    enum Decision { case forward, consume, toggle }
    private static let modifiers: CGEventFlags = [
        .maskAlphaShift, .maskShift, .maskControl, .maskAlternate,
        .maskCommand, .maskHelp,
    ]

    private var consumed = false
    private var fnHeld: Bool

    init(fnHeld: Bool = false) { self.fnHeld = fnHeld }

    // Quartz can attach the Fn flag to an unmodified F5. Track physical Fn separately.
    mutating func handle(
        _ type: CGEventType, key: Int64, flags: CGEventFlags,
        repeated: Bool, physicalFn: @autoclosure () -> Bool
    ) -> Decision {
        if type == .flagsChanged {
            if key == kVK_Function { fnHeld = flags.contains(.maskSecondaryFn) }
            return .forward
        }
        guard key == kVK_F5 else { return .forward }
        if type == .keyUp {
            defer { consumed = false }
            return consumed ? .consume : .forward
        }
        guard type == .keyDown else { return .forward }
        if repeated { return consumed ? .consume : .forward }
        consumed = !fnHeld && flags.intersection(Self.modifiers).isEmpty && !physicalFn()
        return consumed ? .toggle : .forward
    }
}
