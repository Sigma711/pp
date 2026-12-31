use super::{frontmost_pid, main_thread, secure_input, sys, trusted};
use std::{ffi::c_void, marker::PhantomData, ptr, rc::Rc};

pub(super) struct Cf(sys::Ref, PhantomData<Rc<()>>);

impl Cf {
    pub(super) fn owned(raw: sys::Ref) -> Option<Self> {
        (!raw.is_null()).then_some(Self(raw, PhantomData))
    }

    pub(super) fn retained(raw: sys::Ref) -> Option<Self> {
        Self::owned(raw).inspect(|value| unsafe {
            sys::CFRetain(value.raw());
        })
    }

    pub(super) fn raw(&self) -> sys::Ref {
        self.0
    }

    pub(super) fn get_type(&self) -> usize {
        unsafe { sys::CFGetTypeID(self.raw()) }
    }

    pub(super) fn equal(&self, other: &Self) -> bool {
        unsafe { sys::CFEqual(self.raw(), other.raw()) != 0 }
    }

    pub(super) fn string(&self) -> Option<String> {
        if self.get_type() != unsafe { sys::CFStringGetTypeID() } {
            return None;
        }
        let length = unsafe { sys::CFStringGetLength(self.raw()) };
        let mut bytes = vec![0; usize::try_from(length).ok()?.checked_mul(4)?];
        let mut used = 0;
        let converted = unsafe {
            sys::CFStringGetBytes(
                self.raw(),
                sys::Range {
                    location: 0,
                    length,
                },
                sys::UTF8,
                b'?',
                0,
                bytes.as_mut_ptr(),
                isize::try_from(bytes.len()).ok()?,
                &mut used,
            )
        };
        if converted != length {
            return None;
        }
        bytes.truncate(usize::try_from(used).ok()?);
        String::from_utf8(bytes).ok()
    }
}

impl Drop for Cf {
    fn drop(&mut self) {
        if !self.raw().is_null() {
            unsafe { sys::CFRelease(self.raw()) }
        }
    }
}

pub(super) fn cf_string(value: &str) -> Option<Cf> {
    Cf::owned(unsafe {
        sys::CFStringCreateWithBytes(
            ptr::null(),
            value.as_ptr(),
            isize::try_from(value.len()).ok()?,
            sys::UTF8,
            0,
        )
    })
}

pub(super) fn from_ax_output(call: impl FnOnce(*mut sys::Ref) -> i32) -> Option<Cf> {
    let mut result = ptr::null();
    (call(&mut result) == 0)
        .then(|| Cf::owned(result))
        .flatten()
}

pub(super) fn pid(element: &Cf) -> Option<sys::Pid> {
    let mut pid = 0;
    (unsafe { sys::AXUIElementGetPid(element.raw(), &mut pid) } == 0).then_some(pid)
}

pub(super) fn attribute(element: &Cf, name: &str) -> Option<Cf> {
    let name = cf_string(name)?;
    from_ax_output(|value| unsafe {
        sys::AXUIElementCopyAttributeValue(element.raw(), name.raw(), value)
    })
}

fn parameterized(element: &Cf, name: &str, parameter: &Cf) -> Option<Cf> {
    let name = cf_string(name)?;
    from_ax_output(|value| unsafe {
        sys::AXUIElementCopyParameterizedAttributeValue(
            element.raw(),
            name.raw(),
            parameter.raw(),
            value,
        )
    })
}

pub(super) fn string(element: &Cf, name: &str) -> Option<String> {
    attribute(element, name)?.string()
}

pub(super) fn is_element(value: &Cf) -> bool {
    value.get_type() == unsafe { sys::AXUIElementGetTypeID() }
}

pub(super) fn parent(value: &Cf) -> Option<Cf> {
    attribute(value, "AXParent").filter(is_element)
}

fn selected_range(element: &Cf) -> Option<sys::Range> {
    let value = attribute(element, "AXSelectedTextRange")?;
    if value.get_type() != unsafe { sys::AXValueGetTypeID() } {
        return None;
    }
    let mut range = sys::Range::default();
    (unsafe { sys::AXValueGetValue(value.raw(), sys::AX_RANGE, ptr::from_mut(&mut range).cast()) }
        != 0)
        .then_some(range)
}

fn settable(element: &Cf, name: &str) -> bool {
    let Some(name) = cf_string(name) else {
        return false;
    };
    let mut value = 0;
    unsafe {
        sys::AXUIElementIsAttributeSettable(element.raw(), name.raw(), &mut value) == 0
            && value != 0
    }
}

fn set(element: &Cf, name: &str, value: &Cf) -> bool {
    cf_string(name).is_some_and(|name| unsafe {
        sys::AXUIElementSetAttributeValue(element.raw(), name.raw(), value.raw()) == 0
    })
}

fn protected(element: &Cf) -> bool {
    let mut value = ptr::null();
    let error = unsafe {
        sys::AXUIElementCopyAttributeValue(
            element.raw(),
            sys::NSAccessibilityContainsProtectedContentAttribute,
            &mut value,
        )
    };
    error == 0
        && Cf::owned(value).is_some_and(|value| unsafe {
            value.get_type() == sys::CFBooleanGetTypeID()
                && sys::CFBooleanGetValue(value.raw()) != 0
        })
}

pub(super) fn unprotected(element: &Cf, require_application: bool) -> bool {
    let mut current = Cf::retained(element.raw()).expect("existing accessibility element");
    for _ in 0..24 {
        let Some(role) = string(&current, "AXRole") else {
            return false;
        };
        if role == "AXSecureTextField"
            || string(&current, "AXSubrole").as_deref() == Some("AXSecureTextField")
            || protected(&current)
        {
            return false;
        }
        if role == "AXApplication" || (!require_application && role == "AXWindow") {
            return true;
        }
        let Some(next) = attribute(&current, "AXParent") else {
            return !require_application;
        };
        if !is_element(&next) || (require_application && current.equal(&next)) {
            return false;
        }
        current = next;
    }
    false
}

fn focused() -> Option<Cf> {
    if !main_thread() || !trusted() || secure_input() {
        return None;
    }
    let system = Cf::owned(unsafe { sys::AXUIElementCreateSystemWide() })?;
    let element = attribute(&system, "AXFocusedUIElement").filter(is_element)?;
    (pid(&element)? == frontmost_pid()? && unprotected(&element, false)).then_some(element)
}

fn can_replace_value(element: &Cf) -> bool {
    string(element, "AXRole").as_deref() == Some("AXTextField")
        && settable(element, "AXValue")
        && settable(element, "AXSelectedTextRange")
}

pub(super) fn selection_from(element: &Cf) -> Option<String> {
    let nonempty = |text: &String| !text.trim().is_empty();
    string(element, "AXSelectedText")
        .filter(nonempty)
        .or_else(|| {
            let range = attribute(element, "AXSelectedTextMarkerRange")?;
            parameterized(element, "AXStringForTextMarkerRange", &range)?
                .string()
                .filter(nonempty)
        })
        .or_else(|| {
            let range = attribute(element, "AXSelectedTextRange")?;
            if range.get_type() != unsafe { sys::AXValueGetTypeID() } {
                return None;
            }
            parameterized(element, "AXStringForRange", &range)?
                .string()
                .filter(nonempty)
        })
}

pub(super) fn selection() -> Option<String> {
    let element = focused()?;
    if pid(&element)? as u32 == std::process::id() {
        return None;
    }
    let text = selection_from(&element)?;
    focused()?.equal(&element).then_some(text)
}

/// A focused, editable text target captured on the main thread.
pub struct Target {
    element: Cf,
    original_range: Option<sys::Range>,
}

impl Target {
    pub fn capture() -> Option<Self> {
        let element = focused()?;
        if !settable(&element, "AXSelectedText") && !can_replace_value(&element) {
            return None;
        }
        let original_range = selected_range(&element);
        Some(Self {
            element,
            original_range,
        })
    }

    pub fn insert(&self, text: &str) -> bool {
        if text.is_empty() || !self.still_focused() {
            return false;
        }
        let Some(replacement) = cf_string(text) else {
            return false;
        };
        if settable(&self.element, "AXSelectedText") {
            return set(&self.element, "AXSelectedText", &replacement);
        }
        self.replace_value(&replacement)
    }

    fn still_focused(&self) -> bool {
        focused().is_some_and(|focused| {
            focused.equal(&self.element) && selected_range(&focused) == self.original_range
        })
    }

    fn replace_value(&self, replacement: &Cf) -> bool {
        let Some(range) = self.original_range else {
            return false;
        };
        if !can_replace_value(&self.element) {
            return false;
        }
        let Some(value) = attribute(&self.element, "AXValue") else {
            return false;
        };
        if value.get_type() != unsafe { sys::CFStringGetTypeID() } {
            return false;
        }
        let length = unsafe { sys::CFStringGetLength(value.raw()) };
        if range.location < 0
            || range.location > length
            || range.length < 0
            || range.length > length - range.location
            || !self.still_focused()
        {
            return false;
        }
        let Some(value) =
            Cf::owned(unsafe { sys::CFStringCreateMutableCopy(ptr::null(), 0, value.raw()) })
        else {
            return false;
        };
        unsafe { sys::CFStringReplace(value.raw(), range, replacement.raw()) };
        if !set(&self.element, "AXValue", &value) {
            return false;
        }

        let caret = sys::Range {
            location: range.location + unsafe { sys::CFStringGetLength(replacement.raw()) },
            length: 0,
        };
        if let Some(value) = Cf::owned(unsafe {
            sys::AXValueCreate(sys::AX_RANGE, ptr::from_ref(&caret).cast::<c_void>())
        }) {
            set(&self.element, "AXSelectedTextRange", &value);
        }
        true
    }
}
