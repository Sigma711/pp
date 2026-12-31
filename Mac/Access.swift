import AppKit
import ApplicationServices
import Carbon

@MainActor
final class F5Hook {
    private var keys = DictationKey()
    private var tap: CFMachPort?
    private var source: CFRunLoopSource?
    private var action: (() -> Void)?

    func install(_ action: @escaping () -> Void) -> Bool {
        if tap != nil {
            self.action = action
            return true
        }

        let events: CGEventMask =
            (1 << CGEventType.keyDown.rawValue) | (1 << CGEventType.keyUp.rawValue)
            | (1 << CGEventType.flagsChanged.rawValue)
        // The microphone key can be consumed by macOS as a HID Voice Command
        // before it reaches Quartz. This tap handles the F5 keyboard event.
        guard
            let tap = CGEvent.tapCreate(
                tap: .cgSessionEventTap,
                place: .headInsertEventTap,
                options: .defaultTap,
                eventsOfInterest: events,
                callback: { _, type, event, context in
                    guard let context else { return Unmanaged.passUnretained(event) }
                    let hook = Unmanaged<F5Hook>.fromOpaque(context).takeUnretainedValue()
                    return MainActor.assumeIsolated { hook.handle(type, event) }
                },
                userInfo: Unmanaged.passUnretained(self).toOpaque()
            ), let source = CFMachPortCreateRunLoopSource(kCFAllocatorDefault, tap, 0)
        else {
            return false
        }

        self.tap = tap
        self.source = source
        self.action = action
        keys = DictationKey(fnHeld: Self.physicalFnIsDown())
        CFRunLoopAddSource(CFRunLoopGetMain(), source, .commonModes)
        CGEvent.tapEnable(tap: tap, enable: true)
        return true
    }

    func uninstall() {
        if let tap { CFMachPortInvalidate(tap) }
        if let source { CFRunLoopSourceInvalidate(source) }
        tap = nil
        source = nil
        action = nil
        keys = DictationKey()
    }

    deinit {
        if let tap { CFMachPortInvalidate(tap) }
        if let source { CFRunLoopSourceInvalidate(source) }
    }

    private func handle(_ type: CGEventType, _ event: CGEvent) -> Unmanaged<CGEvent>? {
        let forward = Unmanaged.passUnretained(event)
        if type == .tapDisabledByTimeout || type == .tapDisabledByUserInput {
            keys = DictationKey(fnHeld: Self.physicalFnIsDown())
            if let tap { CGEvent.tapEnable(tap: tap, enable: true) }
            return forward
        }

        let key = event.getIntegerValueField(.keyboardEventKeycode)
        let decision = keys.handle(
            type, key: key, flags: event.flags,
            repeated: event.getIntegerValueField(.keyboardEventAutorepeat) != 0,
            physicalFn: Self.physicalFnIsDown())
        switch decision {
        case .forward: return forward
        case .consume: return nil
        case .toggle: break
        }
        // Return promptly so work in another app cannot time out the tap.
        DispatchQueue.main.async { [weak self, weak tap] in
            guard let self, let tap, self.tap === tap else { return }
            self.action?()
        }
        return nil
    }

    private static func physicalFnIsDown() -> Bool {
        CGEventSource.keyState(.hidSystemState, key: CGKeyCode(kVK_Function))
    }
}

@MainActor
final class Target {
    private let element: AXUIElement
    private let originalRange: CFRange?

    private init(element: AXUIElement) {
        self.element = element
        self.originalRange = Self.selectedRange(of: element)
    }

    static func capture() -> Target? {
        guard let element = safeFocusedElement(),
            isSettable(element, kAXSelectedTextAttribute) || canReplaceTextFieldValue(element)
        else { return nil }
        return Target(element: element)
    }

    static func selection() -> String? {
        guard let focused = safeFocusedElement() else { return nil }
        if let text = nonblank(attribute(focused, kAXSelectedTextAttribute)) { return text }
        guard let range = attribute(focused, kAXSelectedTextMarkerRangeAttribute) else { return nil }
        return nonblank(parameterized(focused, kAXStringForTextMarkerRangeParameterizedAttribute, range))
    }

    private static func nonblank(_ value: CFTypeRef?) -> String? {
        guard let text = value as? String, !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
        else { return nil }
        return text
    }

    func insert(_ text: String) -> Bool {
        guard !text.isEmpty, stillFocused() else { return false }
        if Self.isSettable(element, kAXSelectedTextAttribute) {
            return AXUIElementSetAttributeValue(
                element, kAXSelectedTextAttribute as CFString, text as CFString) == .success
        }

        guard Self.canReplaceTextFieldValue(element),
            let range = originalRange,
            let value = Self.attribute(element, kAXValueAttribute) as? NSString,
            range.location >= 0, range.location <= value.length,
            range.length >= 0, range.length <= value.length - range.location,
            stillFocused()
        else { return false }

        let selected = NSRange(location: range.location, length: range.length)
        let replacement = value.replacingCharacters(in: selected, with: text)
        guard
            AXUIElementSetAttributeValue(element, kAXValueAttribute as CFString, replacement as CFString)
                == .success
        else {
            return false
        }

        var caret = CFRange(location: range.location + text.utf16.count, length: 0)
        if let caretValue = AXValueCreate(.cfRange, &caret) {
            _ = AXUIElementSetAttributeValue(element, kAXSelectedTextRangeAttribute as CFString, caretValue)
        }
        return true
    }

    private func stillFocused() -> Bool {
        guard let focused = Self.safeFocusedElement(), CFEqual(element, focused) else { return false }
        let currentRange = Self.selectedRange(of: focused)
        if let originalRange {
            return currentRange?.location == originalRange.location
                && currentRange?.length == originalRange.length
        }
        return currentRange == nil
    }

    private static func safeFocusedElement() -> AXUIElement? {
        guard AXIsProcessTrusted(), !IsSecureEventInputEnabled(),
            let value = attribute(AXUIElementCreateSystemWide(), kAXFocusedUIElementAttribute),
            CFGetTypeID(value) == AXUIElementGetTypeID()
        else { return nil }
        let element = value as! AXUIElement
        return isInFrontmostApplication(element) && hasUnprotectedAncestors(element) ? element : nil
    }

    private static func isInFrontmostApplication(_ element: AXUIElement) -> Bool {
        var pid: pid_t = 0
        return AXUIElementGetPid(element, &pid) == .success
            && pid == NSWorkspace.shared.frontmostApplication?.processIdentifier
    }

    private static func hasUnprotectedAncestors(_ element: AXUIElement) -> Bool {
        var current = element
        // A text node can be exposed as a child of the secure control itself.
        for _ in 0..<24 {
            guard let role = attribute(current, kAXRoleAttribute) as? String,
                role != kAXSecureTextFieldSubrole,
                (attribute(current, kAXSubroleAttribute) as? String) != kAXSecureTextFieldSubrole,
                (attribute(current, NSAccessibility.Attribute.containsProtectedContent.rawValue) as? Bool)
                    != true
            else { return false }
            if role == kAXWindowRole || role == kAXApplicationRole { return true }
            guard let parent = attribute(current, kAXParentAttribute) else { return true }
            guard CFGetTypeID(parent) == AXUIElementGetTypeID() else { return false }
            current = parent as! AXUIElement
        }
        return false
    }

    private static func canReplaceTextFieldValue(_ element: AXUIElement) -> Bool {
        (attribute(element, kAXRoleAttribute) as? String) == kAXTextFieldRole
            && isSettable(element, kAXValueAttribute) && isSettable(element, kAXSelectedTextRangeAttribute)
    }

    private static func selectedRange(of element: AXUIElement) -> CFRange? {
        rangeValue(attribute(element, kAXSelectedTextRangeAttribute))
    }

    private static func rangeValue(_ attribute: CFTypeRef?) -> CFRange? {
        guard let value = attribute, CFGetTypeID(value) == AXValueGetTypeID() else { return nil }
        var range = CFRange()
        return AXValueGetValue(value as! AXValue, .cfRange, &range) ? range : nil
    }

    private static func attribute(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
        var value: CFTypeRef?
        return AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success ? value : nil
    }

    private static func parameterized(_ element: AXUIElement, _ name: String, _ parameter: CFTypeRef)
        -> CFTypeRef?
    {
        var value: CFTypeRef?
        return AXUIElementCopyParameterizedAttributeValue(element, name as CFString, parameter, &value)
            == .success
            ? value : nil
    }

    private static func isSettable(_ element: AXUIElement, _ name: String) -> Bool {
        var settable = DarwinBoolean(false)
        return AXUIElementIsAttributeSettable(element, name as CFString, &settable) == .success
            && settable.boolValue
    }
}
