import AppKit
import ApplicationServices
import Carbon

/// Observes the native Look Up popover in the frontmost app's accessibility tree.
@MainActor
final class LookupHook {
    private static let popoverRole = NSAccessibility.Role.popover.rawValue
    private static let dictionaryButtonID = "lookup.ui.open.dictionary"
    private static let containerRoles: Set<String> = [
        popoverRole, kAXScrollAreaRole, kAXTableRole, kAXRowRole, kAXCellRole, kAXGroupRole,
    ]

    private var action: ((String) -> Void)?
    private var activationObserver: (any NSObjectProtocol)?
    private var observer: AXObserver?
    private var observedPID: pid_t?
    private var pending: Task<Void, Never>?
    private var pendingPopover: AXUIElement?
    private var handledPopover: AXUIElement?

    isolated deinit {
        uninstall()
    }

    func install(_ action: @escaping (String) -> Void) {
        self.action = action
        if activationObserver == nil {
            activationObserver = NSWorkspace.shared.notificationCenter.addObserver(
                forName: NSWorkspace.didActivateApplicationNotification,
                object: nil,
                queue: .main
            ) { [weak self] _ in
                MainActor.assumeIsolated { self?.observeFrontmostApplication() }
            }
        }
        observeFrontmostApplication()
    }

    func uninstall() {
        if let activationObserver {
            NSWorkspace.shared.notificationCenter.removeObserver(activationObserver)
            self.activationObserver = nil
        }
        stopObserving()
        action = nil
    }

    private func stopObserving() {
        if let observer {
            CFRunLoopRemoveSource(CFRunLoopGetMain(), AXObserverGetRunLoopSource(observer), .commonModes)
        }
        observer = nil
        observedPID = nil
        pending?.cancel()
        pending = nil
        pendingPopover = nil
        handledPopover = nil
    }

    private func observeFrontmostApplication() {
        guard AXIsProcessTrusted(),
            let pid = NSWorkspace.shared.frontmostApplication?.processIdentifier,
            pid != ProcessInfo.processInfo.processIdentifier
        else {
            stopObserving()
            return
        }
        guard observedPID != pid else { return }
        stopObserving()

        var newObserver: AXObserver?
        guard
            AXObserverCreate(
                pid,
                { _, element, _, context in
                    guard let context else { return }
                    let hook = Unmanaged<LookupHook>.fromOpaque(context).takeUnretainedValue()
                    MainActor.assumeIsolated { hook.popoverAppeared(element) }
                }, &newObserver) == .success, let newObserver
        else { return }

        let app = AXUIElementCreateApplication(pid)
        let context = Unmanaged.passUnretained(self).toOpaque()
        let notifications = [
            kAXCreatedNotification, kAXFocusedUIElementChangedNotification, kAXWindowCreatedNotification,
        ]
        let added = notifications.map { notification in
            AXObserverAddNotification(newObserver, app, notification as CFString, context)
        }
        guard added.contains(.success) else { return }
        observedPID = pid
        observer = newObserver
        CFRunLoopAddSource(CFRunLoopGetMain(), AXObserverGetRunLoopSource(newObserver), .commonModes)
    }

    private func popoverAppeared(_ element: AXUIElement) {
        guard action != nil, AXIsProcessTrusted(), !IsSecureEventInputEnabled(),
            let pid = observedPID, Self.pid(of: element) == pid,
            NSWorkspace.shared.frontmostApplication?.processIdentifier == pid,
            let popover = Self.enclosingPopover(element),
            pendingPopover.map({ CFEqual($0, popover) }) != true,
            handledPopover.map({ CFEqual($0, popover) }) != true
        else { return }

        pending?.cancel()
        pendingPopover = popover
        // Give the remote dictionary view one opportunity to populate its AX children.
        pending = Task { [weak self] in
            try? await Task.sleep(for: .milliseconds(150))
            guard !Task.isCancelled, let self, let popover = self.pendingPopover else { return }
            self.pending = nil
            self.pendingPopover = nil
            self.handle(popover, pid: pid)
        }
    }

    private func handle(_ popover: AXUIElement, pid: pid_t) {
        guard let action, observedPID == pid, AXIsProcessTrusted(), !IsSecureEventInputEnabled(),
            NSWorkspace.shared.frontmostApplication?.processIdentifier == pid,
            Self.string(popover, kAXRoleAttribute) == Self.popoverRole,
            let source = Self.element(popover, kAXParentAttribute),
            Self.pid(of: source) == pid,
            Self.isUnprotected(source),
            let lookup = Self.dictionaryContents(of: popover)
        else { return }

        let selected = Self.nonblank(Self.string(source, kAXSelectedTextAttribute)) ?? Target.selection()
        let text =
            selected.flatMap { selection in
                lookup.isEmpty
                    || lookup.contains(where: { $0.caseInsensitiveCompare(selection) == .orderedSame })
                    ? selection : nil
            } ?? lookup.first

        guard let text, !IsSecureEventInputEnabled(),
            NSWorkspace.shared.frontmostApplication?.processIdentifier == pid,
            AXUIElementPerformAction(popover, kAXCancelAction as CFString) == .success
        else { return }
        handledPopover = popover
        action(text)
    }

    /// Returns the native dictionary headings only after its namespaced control is found.
    private static func dictionaryContents(of popover: AXUIElement) -> [String]? {
        var queue = [popover]
        var headings: [String] = []
        var hasDictionaryButton = false
        var index = 0
        while index < min(queue.count, 100) {
            let current = queue[index]
            index += 1
            guard let role = string(current, kAXRoleAttribute) else { continue }
            if role == kAXButtonRole && string(current, kAXIdentifierAttribute) == dictionaryButtonID {
                hasDictionaryButton = true
            } else if role == "AXWebArea" {
                if let heading = nonblank(string(current, kAXDescriptionAttribute)) {
                    headings.append(heading)
                }
            } else if containerRoles.contains(role) {
                let children = attribute(current, kAXChildrenAttribute) as? [AXUIElement] ?? []
                queue.append(contentsOf: children.prefix(30))
            }
        }
        return hasDictionaryButton ? headings : nil
    }

    private static func enclosingPopover(_ element: AXUIElement) -> AXUIElement? {
        var current = element
        for _ in 0..<10 {
            let role = string(current, kAXRoleAttribute)
            if role == popoverRole { return current }
            guard role != kAXWindowRole, role != kAXApplicationRole,
                let parent = Self.element(current, kAXParentAttribute)
            else { return nil }
            current = parent
        }
        return nil
    }

    private static func isUnprotected(_ element: AXUIElement) -> Bool {
        var current = element
        for _ in 0..<24 {
            guard let role = string(current, kAXRoleAttribute),
                role != kAXSecureTextFieldSubrole,
                string(current, kAXSubroleAttribute) != kAXSecureTextFieldSubrole,
                (attribute(current, NSAccessibility.Attribute.containsProtectedContent.rawValue) as? Bool)
                    != true
            else { return false }
            if role == kAXApplicationRole { return true }
            guard let parent = Self.element(current, kAXParentAttribute), !CFEqual(parent, current) else {
                return false
            }
            current = parent
        }
        return false
    }

    private static func pid(of element: AXUIElement) -> pid_t? {
        var pid: pid_t = 0
        return AXUIElementGetPid(element, &pid) == .success ? pid : nil
    }

    private static func attribute(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
        var value: CFTypeRef?
        return AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success ? value : nil
    }

    private static func string(_ element: AXUIElement, _ name: String) -> String? {
        attribute(element, name) as? String
    }

    private static func element(_ element: AXUIElement, _ name: String) -> AXUIElement? {
        guard let value = attribute(element, name), CFGetTypeID(value) == AXUIElementGetTypeID() else {
            return nil
        }
        return (value as! AXUIElement)
    }

    private static func nonblank(_ text: String?) -> String? {
        guard let value = text?.trimmingCharacters(in: .whitespacesAndNewlines),
            !value.isEmpty, value.utf8.count <= 16_384
        else { return nil }
        return value
    }
}
