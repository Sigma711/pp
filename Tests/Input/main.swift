import Carbon
import CoreGraphics

var keys = DictationKey()
func press(
    _ code: Int = kVK_F5, _ type: CGEventType = .keyDown, flags: CGEventFlags = [],
    repeated: Bool = false, fn: Bool = false
) -> DictationKey.Decision {
    keys.handle(type, key: Int64(code), flags: flags, repeated: repeated, physicalFn: fn)
}
precondition(press() == .toggle)
precondition(press(repeated: true) == .consume)
precondition(press(kVK_F5, .keyUp) == .consume)
precondition(press(kVK_F13) == .forward)
precondition(press(fn: true) == .forward)
for flag: CGEventFlags in [.maskControl, .maskAlternate, .maskCommand, .maskShift] {
    precondition(press(flags: flag) == .forward)
    precondition(press(repeated: true) == .forward)
    precondition(press(kVK_F5, .keyUp) == .forward)
}
precondition(press(kVK_Function, .flagsChanged, flags: .maskSecondaryFn) == .forward)
precondition(press(flags: .maskSecondaryFn) == .forward)
precondition(press(kVK_Function, .flagsChanged) == .forward)
precondition(press(flags: .maskSecondaryFn) == .toggle)
print("Dictation key tests passed")
