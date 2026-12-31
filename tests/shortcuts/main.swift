import AppKit
import Carbon.HIToolbox

let first = TranslationKey(key: UInt16(kVK_ANSI_T), flags: [.option], name: "t")!
let second = TranslationKey(key: UInt16(kVK_ANSI_V), flags: [.option], name: "v")!
let third = TranslationKey(key: UInt16(kVK_ANSI_B), flags: [.command], name: "b")!
precondition(ShortcutAction.selection.storage == "selectionShortcut")
precondition(ShortcutAction.clipboard.storage == "clipboardShortcut")
precondition(TranslationKey(key: UInt16(kVK_F5), flags: [.command], name: "F5") == nil)
var bindings = ShortcutBindings()
precondition(bindings.replace(.selection, with: first) { $0 == 1 })
precondition(bindings.replace(.clipboard, with: second) { $0 == 2 })
precondition(!bindings.replace(.clipboard, with: first) { _ in fatalError("duplicate registration") })
precondition(!bindings.replace(.selection, with: third) { _ in false })
precondition(bindings.event(1, down: true)! == (.selection, true))
precondition(bindings.event(1, down: true)! == (.selection, false))
precondition(bindings.event(2, down: true)! == (.clipboard, true))
precondition(bindings.event(2, down: false)! == (.clipboard, false))
precondition(bindings.replace(.clipboard, with: third) { $0 == 3 })
precondition(bindings.event(2, down: true) == nil)
bindings.clear(.selection)
precondition(bindings.event(1, down: true) == nil)
precondition(bindings.event(3, down: true)! == (.clipboard, true))
print("Independent translation shortcuts passed")
