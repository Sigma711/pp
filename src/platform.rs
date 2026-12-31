//! AppKit calls and main-queue dispatch. All UI strings are borrowed for one call.
use std::ffi::{CStr, CString, c_char, c_void};

unsafe extern "C" {
    fn pp_ui_run(handler: extern "C" fn(*const c_char));
    fn pp_ui_call(op: *const c_char, key: *const c_char, value: *const c_char) -> *mut c_char;
    static _dispatch_main_q: u8;
    fn dispatch_after_f(
        when: u64,
        queue: *const c_void,
        context: *mut c_void,
        work: unsafe extern "C" fn(*mut c_void),
    );
    fn dispatch_time(when: u64, delta: i64) -> u64;
}

pub fn run() {
    extern "C" fn event(command: *const c_char) {
        if let Ok(command) = unsafe { CStr::from_ptr(command) }.to_str() {
            crate::app::handle(command)
        }
    }
    unsafe { pp_ui_run(event) }
}

pub fn call(op: &str, key: &str, value: &str) -> String {
    let (Ok(op), Ok(key), Ok(value)) = (CString::new(op), CString::new(key), CString::new(value))
    else {
        return String::new();
    };
    unsafe {
        let raw = pp_ui_call(op.as_ptr(), key.as_ptr(), value.as_ptr());
        if raw.is_null() {
            return String::new();
        }
        let result = CStr::from_ptr(raw).to_string_lossy().into_owned();
        libc::free(raw.cast());
        result
    }
}

pub fn t(key: &str) -> String {
    call("t", key, "")
}
pub fn read(key: &str) -> String {
    call("read", key, "")
}
pub fn enabled(key: &str) -> bool {
    read(key) == "1"
}

pub fn on_main(task: impl FnOnce() + Send + 'static) {
    later(0, task)
}

pub fn later<F: FnOnce() + 'static>(ms: u64, task: F) {
    extern "C" fn invoke<F: FnOnce()>(ctx: *mut c_void) {
        // GCD invokes the callback once, returning ownership to the main thread.
        let task = unsafe { Box::from_raw(ctx.cast::<F>()) };
        task();
    }
    unsafe {
        let when = dispatch_time(0, (ms as i64).saturating_mul(1_000_000));
        dispatch_after_f(
            when,
            (&raw const _dispatch_main_q).cast(),
            Box::into_raw(Box::new(task)).cast(),
            invoke::<F>,
        );
    }
}
