// Small bindings for the macOS APIs used by accessibility and the Quartz event tap.
use std::ffi::{c_char, c_void};

pub(super) type Ref = *const c_void;
pub(super) type Pid = i32;
pub(super) type Callback = unsafe extern "C" fn(*mut c_void);
pub(super) type EventCallback = unsafe extern "C" fn(Ref, u32, Ref, *mut c_void) -> Ref;
pub(super) type AxCallback = unsafe extern "C" fn(Ref, Ref, Ref, *mut c_void);

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Range {
    pub location: isize,
    pub length: isize,
}

pub(super) const UTF8: u32 = 0x0800_0100;
pub(super) const AX_RANGE: u32 = 4;
pub(super) const AX_ATTRIBUTE_UNSUPPORTED: i32 = -25205;
pub(super) const AX_NO_VALUE: i32 = -25212;
pub(super) const SESSION_EVENT_TAP: u32 = 1;
pub(super) const HEAD_INSERT_TAP: u32 = 0;
pub(super) const ACTIVE_EVENT_TAP: u32 = 0;
pub(super) const TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
pub(super) const TAP_DISABLED_BY_INPUT: u32 = 0xFFFF_FFFF;
pub(super) const KEYBOARD_AUTOREPEAT: u32 = 8;
pub(super) const KEYBOARD_KEYCODE: u32 = 9;
pub(super) const HID_SYSTEM_STATE: i32 = 1;
pub(super) const COMPARE_CASE_INSENSITIVE: usize = 1;

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    pub static kCFRunLoopCommonModes: Ref;
    pub static kCFBooleanTrue: Ref;
    // The dictionary callbacks are opaque here because only their addresses are used.
    pub static kCFTypeDictionaryKeyCallBacks: u8;
    pub static kCFTypeDictionaryValueCallBacks: u8;
    pub fn CFRetain(value: Ref) -> Ref;
    pub fn CFRelease(value: Ref);
    pub fn CFEqual(left: Ref, right: Ref) -> u8;
    pub fn CFGetTypeID(value: Ref) -> usize;
    pub fn CFStringGetTypeID() -> usize;
    pub fn CFStringCreateWithBytes(
        allocator: Ref,
        bytes: *const u8,
        count: isize,
        encoding: u32,
        external: u8,
    ) -> Ref;
    pub fn CFStringTokenizerCreate(
        allocator: Ref,
        text: Ref,
        range: Range,
        options: usize,
        locale: Ref,
    ) -> Ref;
    pub fn CFStringTokenizerAdvanceToNextToken(tokenizer: Ref) -> usize;
    pub fn CFStringTokenizerGetCurrentTokenRange(tokenizer: Ref) -> Range;
    pub fn CFStringGetLength(value: Ref) -> isize;
    pub fn CFStringCompare(left: Ref, right: Ref, options: usize) -> isize;
    pub fn CFStringGetBytes(
        value: Ref,
        range: Range,
        encoding: u32,
        loss_byte: u8,
        external: u8,
        buffer: *mut u8,
        buffer_size: isize,
        used: *mut isize,
    ) -> isize;
    pub fn CFStringCreateMutableCopy(allocator: Ref, maximum: isize, value: Ref) -> Ref;
    pub fn CFStringReplace(value: Ref, range: Range, replacement: Ref);
    pub fn CFBooleanGetTypeID() -> usize;
    pub fn CFBooleanGetValue(value: Ref) -> u8;
    pub fn CFArrayGetTypeID() -> usize;
    pub fn CFArrayGetCount(value: Ref) -> isize;
    pub fn CFArrayGetValueAtIndex(value: Ref, index: isize) -> Ref;
    pub fn CFDictionaryCreate(
        allocator: Ref,
        keys: *const Ref,
        values: *const Ref,
        count: isize,
        key_callbacks: Ref,
        value_callbacks: Ref,
    ) -> Ref;
    pub fn CFRunLoopGetMain() -> Ref;
    pub fn CFRunLoopAddSource(loop_: Ref, source: Ref, mode: Ref);
    pub fn CFRunLoopRemoveSource(loop_: Ref, source: Ref, mode: Ref);
    pub fn CFMachPortCreateRunLoopSource(allocator: Ref, port: Ref, order: isize) -> Ref;
    pub fn CFMachPortInvalidate(port: Ref);
    pub fn CFRunLoopSourceInvalidate(source: Ref);
}

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    pub static kAXTrustedCheckOptionPrompt: Ref;
    pub fn AXIsProcessTrusted() -> u8;
    pub fn AXIsProcessTrustedWithOptions(options: Ref) -> u8;
    pub fn AXUIElementCreateSystemWide() -> Ref;
    pub fn AXUIElementCreateApplication(pid: Pid) -> Ref;
    pub fn AXUIElementGetTypeID() -> usize;
    pub fn AXUIElementGetPid(element: Ref, pid: *mut Pid) -> i32;
    pub fn AXUIElementCopyAttributeValue(element: Ref, name: Ref, value: *mut Ref) -> i32;
    pub fn AXUIElementCopyParameterizedAttributeValue(
        element: Ref,
        name: Ref,
        parameter: Ref,
        value: *mut Ref,
    ) -> i32;
    pub fn AXUIElementIsAttributeSettable(element: Ref, name: Ref, value: *mut u8) -> i32;
    pub fn AXUIElementSetAttributeValue(element: Ref, name: Ref, value: Ref) -> i32;
    pub fn AXUIElementPerformAction(element: Ref, action: Ref) -> i32;
    pub fn AXValueGetTypeID() -> usize;
    pub fn AXValueGetValue(value: Ref, kind: u32, out: *mut c_void) -> u8;
    pub fn AXValueCreate(kind: u32, value: *const c_void) -> Ref;
    pub fn AXObserverCreate(pid: Pid, callback: AxCallback, observer: *mut Ref) -> i32;
    pub fn AXObserverGetRunLoopSource(observer: Ref) -> Ref;
    pub fn AXObserverAddNotification(
        observer: Ref,
        element: Ref,
        name: Ref,
        context: *mut c_void,
    ) -> i32;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    pub fn CGEventTapCreate(
        location: u32,
        placement: u32,
        options: u32,
        mask: u64,
        callback: EventCallback,
        context: *mut c_void,
    ) -> Ref;
    pub fn CGEventTapEnable(tap: Ref, enabled: bool);
    pub fn CGEventGetFlags(event: Ref) -> u64;
    pub fn CGEventGetIntegerValueField(event: Ref, field: u32) -> i64;
    pub fn CGEventSourceKeyState(state: i32, key: u16) -> bool;
}

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    pub fn IsSecureEventInputEnabled() -> u8;
}

#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {
    pub static NSWorkspaceDidActivateApplicationNotification: Ref;
    pub static NSAccessibilityContainsProtectedContentAttribute: Ref;
}

#[link(name = "objc")]
unsafe extern "C" {
    pub fn objc_getClass(name: *const c_char) -> Ref;
    pub fn objc_allocateClassPair(superclass: Ref, name: *const c_char, extra: usize) -> Ref;
    pub fn objc_registerClassPair(class: Ref);
    pub fn objc_disposeClassPair(class: Ref);
    pub fn class_addMethod(
        class: Ref,
        selector: Ref,
        implementation: unsafe extern "C" fn(Ref, Ref, Ref),
        types: *const c_char,
    ) -> bool;
    pub fn sel_registerName(name: *const c_char) -> Ref;
    pub fn objc_msgSend();
    pub fn objc_release(object: Ref);
}

unsafe extern "C" {
    pub static _dispatch_main_q: u8;
    pub fn pthread_main_np() -> i32;
    pub fn dispatch_async_f(queue: Ref, context: *mut c_void, callback: Callback);
    pub fn dispatch_after_f(time: u64, queue: Ref, context: *mut c_void, callback: Callback);
    pub fn dispatch_time(when: u64, delta: i64) -> u64;
}
