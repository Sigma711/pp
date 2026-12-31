mod ax;
mod key;
mod lookup;
mod sys;

pub use ax::{Capture, Target};

use ax::Cf;
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr,
};

macro_rules! message {
    ($signature:ty, $receiver:expr, $selector:literal $(, $argument:expr)*) => {{
        let call: $signature = std::mem::transmute(sys::objc_msgSend as *const ());
        call($receiver, sys::sel_registerName($selector.as_ptr()) $(, $argument)*)
    }};
}
use message;

thread_local! {
    static HOOKS: RefCell<Option<Hooks>> = const { RefCell::new(None) };
    static SEQUENCE: Cell<usize> = const { Cell::new(0) };
}

struct Hooks {
    on_f5: fn(),
    on_lookup: fn(String),
    tap: Option<Tap>,
    lookup: Option<lookup::Lookup>,
}

fn main_thread() -> bool {
    unsafe { sys::pthread_main_np() != 0 }
}

pub fn trusted() -> bool {
    unsafe { sys::AXIsProcessTrusted() != 0 }
}

/// Read the current selection only in response to an explicit user command.
pub fn selected_text() -> Option<String> {
    ax::selection()
}

pub fn request_permission() {
    if !main_thread() {
        return;
    }
    let options = Cf::owned(unsafe {
        sys::CFDictionaryCreate(
            ptr::null(),
            &sys::kAXTrustedCheckOptionPrompt,
            &sys::kCFBooleanTrue,
            1,
            ptr::addr_of!(sys::kCFTypeDictionaryKeyCallBacks).cast(),
            ptr::addr_of!(sys::kCFTypeDictionaryValueCallBacks).cast(),
        )
    });
    if let Some(options) = options {
        unsafe { sys::AXIsProcessTrustedWithOptions(options.raw()) };
    }
}

/// Installs the main-run-loop observers and reports whether the F5 tap is active.
pub fn install(on_f5: fn(), on_lookup: fn(String)) -> bool {
    if !main_thread() {
        return false;
    }
    if !trusted() {
        uninstall();
        return false;
    }
    let installed = with_hooks(|slot| {
        let hooks = slot.get_or_insert_with(|| Hooks {
            on_f5,
            on_lookup,
            tap: None,
            lookup: None,
        });
        hooks.on_f5 = on_f5;
        hooks.on_lookup = on_lookup;
        if hooks.tap.is_none() {
            hooks.tap = Tap::attach();
        }
        hooks.tap.is_some()
    })
    .unwrap_or(false);
    set_lookup_enabled(true);
    installed
}

pub fn set_lookup_enabled(enabled: bool) {
    if !main_thread() {
        return;
    }
    with_hooks(|slot| {
        let Some(hooks) = slot else { return };
        if !enabled {
            hooks.lookup = None;
        } else {
            if hooks.lookup.is_none() {
                hooks.lookup = lookup::Lookup::new();
            }
            if let Some(lookup) = &mut hooks.lookup {
                lookup.observe_frontmost();
            }
        }
    });
}

pub fn uninstall() {
    if main_thread() {
        with_hooks(|slot| *slot = None);
    }
}

fn with_hooks<R>(call: impl FnOnce(&mut Option<Hooks>) -> R) -> Option<R> {
    HOOKS
        .try_with(|slot| slot.try_borrow_mut().ok().map(|mut hooks| call(&mut hooks)))
        .ok()
        .flatten()
}

fn next_sequence() -> usize {
    SEQUENCE.with(|sequence| {
        let next = sequence.get().wrapping_add(1);
        sequence.set(next);
        next
    })
}

fn secure_input() -> bool {
    unsafe { sys::IsSecureEventInputEnabled() != 0 }
}

fn frontmost_pid() -> Option<sys::Pid> {
    use sys::Ref;
    unsafe {
        let class = sys::objc_getClass(c"NSWorkspace".as_ptr());
        let workspace = message!(
            unsafe extern "C" fn(Ref, Ref) -> Ref,
            class,
            c"sharedWorkspace"
        );
        let app = message!(
            unsafe extern "C" fn(Ref, Ref) -> Ref,
            workspace,
            c"frontmostApplication"
        );
        if app.is_null() {
            return None;
        }
        Some(message!(
            unsafe extern "C" fn(Ref, Ref) -> sys::Pid,
            app,
            c"processIdentifier"
        ))
    }
}

fn main_queue() -> sys::Ref {
    ptr::addr_of!(sys::_dispatch_main_q).cast()
}

struct Tap {
    port: Cf,
    source: Cf,
    keys: key::Key,
    generation: usize,
}

impl Tap {
    fn attach() -> Option<Self> {
        let mask = (1 << key::DOWN) | (1 << key::UP) | (1 << key::FLAGS);
        let port = Cf::owned(unsafe {
            sys::CGEventTapCreate(
                sys::SESSION_EVENT_TAP,
                sys::HEAD_INSERT_TAP,
                sys::ACTIVE_EVENT_TAP,
                mask,
                key_event,
                ptr::null_mut(),
            )
        })?;
        let Some(source) =
            Cf::owned(unsafe { sys::CFMachPortCreateRunLoopSource(ptr::null(), port.raw(), 0) })
        else {
            unsafe { sys::CFMachPortInvalidate(port.raw()) };
            return None;
        };
        unsafe {
            sys::CFRunLoopAddSource(
                sys::CFRunLoopGetMain(),
                source.raw(),
                sys::kCFRunLoopCommonModes,
            );
            sys::CGEventTapEnable(port.raw(), true);
        }
        Some(Self {
            port,
            source,
            keys: key::Key::new(physical_fn_is_down()),
            generation: next_sequence(),
        })
    }

    fn handle(&mut self, kind: u32, event: sys::Ref) -> sys::Ref {
        if matches!(
            kind,
            sys::TAP_DISABLED_BY_TIMEOUT | sys::TAP_DISABLED_BY_INPUT
        ) {
            self.keys = key::Key::new(physical_fn_is_down());
            unsafe { sys::CGEventTapEnable(self.port.raw(), true) };
            return event;
        }
        let decision = unsafe {
            self.keys.handle(
                kind,
                sys::CGEventGetIntegerValueField(event, sys::KEYBOARD_KEYCODE),
                sys::CGEventGetFlags(event),
                sys::CGEventGetIntegerValueField(event, sys::KEYBOARD_AUTOREPEAT) != 0,
                physical_fn_is_down,
            )
        };
        match decision {
            key::Decision::Forward => event,
            key::Decision::Consume => ptr::null(),
            key::Decision::Toggle => {
                // Return to Quartz before running application code.
                unsafe {
                    sys::dispatch_async_f(
                        main_queue(),
                        ptr::without_provenance_mut(self.generation),
                        toggle,
                    );
                }
                ptr::null()
            }
        }
    }
}

impl Drop for Tap {
    fn drop(&mut self) {
        unsafe {
            sys::CFMachPortInvalidate(self.port.raw());
            sys::CFRunLoopSourceInvalidate(self.source.raw());
        }
    }
}

fn physical_fn_is_down() -> bool {
    unsafe { sys::CGEventSourceKeyState(sys::HID_SYSTEM_STATE, key::FN as u16) }
}

unsafe extern "C" fn key_event(
    _: sys::Ref,
    kind: u32,
    event: sys::Ref,
    _: *mut c_void,
) -> sys::Ref {
    catch_unwind(AssertUnwindSafe(|| {
        with_hooks(|slot| {
            slot.as_mut()
                .and_then(|hooks| hooks.tap.as_mut())
                .map_or(event, |tap| tap.handle(kind, event))
        })
        .unwrap_or(event)
    }))
    .unwrap_or(event)
}

unsafe extern "C" fn toggle(context: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let action = with_hooks(|slot| {
            let hooks = slot.as_ref()?;
            (hooks.tap.as_ref()?.generation == context.addr()).then_some(hooks.on_f5)
        })
        .flatten();
        if let Some(action) = action {
            action();
        }
    }));
}
