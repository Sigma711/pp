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
        != 0
        && range.location >= 0
        && range.length >= 0)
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

fn optional_attribute(element: &Cf, name: sys::Ref) -> Result<Option<Cf>, ()> {
    let mut value = ptr::null();
    match unsafe { sys::AXUIElementCopyAttributeValue(element.raw(), name, &mut value) } {
        0 => Cf::owned(value).map(Some).ok_or(()),
        sys::AX_ATTRIBUTE_UNSUPPORTED | sys::AX_NO_VALUE => Ok(None),
        _ => Err(()),
    }
}

fn flag(value: &Cf) -> Option<bool> {
    (value.get_type() == unsafe { sys::CFBooleanGetTypeID() })
        .then(|| unsafe { sys::CFBooleanGetValue(value.raw()) != 0 })
}

fn protected(element: &Cf) -> Result<bool, ()> {
    let name = unsafe { sys::NSAccessibilityContainsProtectedContentAttribute };
    match optional_attribute(element, name)? {
        Some(value) => flag(&value).ok_or(()),
        None => Ok(false),
    }
}

pub(super) fn unprotected(element: &Cf, require_application: bool) -> bool {
    let mut current = Cf::retained(element.raw()).expect("existing accessibility element");
    for _ in 0..24 {
        let Some(role) = string(&current, "AXRole") else {
            return false;
        };
        if role == "AXSecureTextField"
            || string(&current, "AXSubrole").as_deref() == Some("AXSecureTextField")
            || protected(&current).unwrap_or(false)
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
    let element = focused_element(frontmost_pid()?).ok()??;
    (unprotected(&element, false) && pid(&element)? == frontmost_pid()? && !secure_input())
        .then_some(element)
}

fn text_control(role: &str) -> bool {
    matches!(role, "AXTextField" | "AXTextArea" | "AXComboBox")
}

fn can_replace_value(role: &str, settable: impl Fn(&str) -> bool) -> bool {
    text_control(role) && settable("AXValue") && settable("AXSelectedTextRange")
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

pub enum Capture {
    Target(Target),
    Pending(i32),
    Unavailable,
    Blocked,
}

struct Focus {
    element: Cf,
    role: String,
    in_web_area: bool,
}

// A system-wide lookup can return kAXErrorCannotComplete even while the
// foreground application can identify its editor. Never use a different PID.
fn resolve_focus<T>(
    system: Result<Option<T>, ()>,
    application: impl FnOnce() -> Result<Option<T>, ()>,
    valid: impl Fn(&T) -> bool,
    container: impl Fn(&T) -> bool,
) -> Result<Option<T>, ()> {
    if let Ok(Some(element)) = &system {
        if !valid(element) {
            return Err(());
        }
        if !container(element) {
            return system;
        }
    }
    match application()? {
        Some(element) if valid(&element) => Ok(Some(element)),
        Some(_) => Err(()),
        None => Ok(system.unwrap_or_default()),
    }
}

fn focused_element(frontmost: sys::Pid) -> Result<Option<Cf>, ()> {
    let name = cf_string("AXFocusedUIElement").ok_or(())?;
    let system = Cf::owned(unsafe { sys::AXUIElementCreateSystemWide() }).ok_or(())?;
    resolve_focus(
        optional_attribute(&system, name.raw()),
        || {
            let app =
                Cf::owned(unsafe { sys::AXUIElementCreateApplication(frontmost) }).ok_or(())?;
            optional_attribute(&app, name.raw())
        },
        |element| is_element(element) && pid(element) == Some(frontmost),
        |element| {
            matches!(
                string(element, "AXRole").as_deref(),
                Some("AXApplication" | "AXWindow")
            )
        },
    )
}

fn dictation_focus() -> Result<Option<Focus>, ()> {
    if !main_thread() || !trusted() || secure_input() {
        return Err(());
    }
    let frontmost = frontmost_pid().ok_or(())?;
    let element = focused_element(frontmost)?;
    let Some(element) = element else {
        return if frontmost_pid() == Some(frontmost) && !secure_input() {
            Ok(None)
        } else {
            Err(())
        };
    };
    if !is_element(&element) || pid(&element) != Some(frontmost) {
        return Err(());
    }
    let role = string(&element, "AXRole").ok_or(())?;
    let in_web_area = safe_ancestry(&element)?;
    if frontmost_pid() != Some(frontmost) || secure_input() {
        return Err(());
    }
    Ok(Some(Focus {
        element,
        role,
        in_web_area,
    }))
}

fn safe_ancestry(element: &Cf) -> Result<bool, ()> {
    let mut current = Cf::retained(element.raw()).ok_or(())?;
    let parent_name = cf_string("AXParent").ok_or(())?;
    let subrole_name = cf_string("AXSubrole").ok_or(())?;
    let mut in_web_area = false;
    for _ in 0..128 {
        let role = string(&current, "AXRole").ok_or(())?;
        let subrole = optional_attribute(&current, subrole_name.raw())?;
        if role == "AXSecureTextField"
            || subrole.and_then(|value| value.string()).as_deref() == Some("AXSecureTextField")
            || protected(&current)?
        {
            return Err(());
        }
        in_web_area |= role == "AXWebArea";
        if matches!(role.as_str(), "AXWindow" | "AXApplication") {
            return Ok(in_web_area);
        }
        let next = optional_attribute(&current, parent_name.raw())?.ok_or(())?;
        if !is_element(&next) || current.equal(&next) {
            return Err(());
        }
        current = next;
    }
    Err(())
}

#[derive(Clone, Copy)]
enum Write {
    Selection,
    Value { web: bool },
}

#[derive(Default)]
struct Selection {
    range: Option<sys::Range>,
    marker: Option<Cf>,
}

impl Selection {
    fn read(element: &Cf) -> Self {
        let range = selected_range(element);
        Self {
            range,
            marker: range
                .is_none()
                .then(|| attribute(element, "AXSelectedTextMarkerRange"))
                .flatten(),
        }
    }

    fn matches(&self, current: &Self) -> bool {
        let markers_match = match (&self.marker, &current.marker) {
            (Some(original), Some(current)) => original.equal(current),
            (None, None) => true,
            _ => false,
        };
        (self.range.is_some() || self.marker.is_some())
            && self.range == current.range
            && markers_match
    }
}

fn read_only(focus: &Focus) -> bool {
    let flag_for = |name| attribute(&focus.element, name).as_ref().and_then(flag);
    flag_for("AXEnabled") == Some(false)
        || flag_for("AXEditable") == Some(false)
        || ["AXReadOnly", "AXARIAReadOnly"].into_iter().any(|name| {
            attribute(&focus.element, name).is_some_and(|value| {
                flag(&value) == Some(true) || value.string().as_deref() == Some("true")
            })
        })
        // WebKit exposes a selected-text setter even for readonly text controls.
        || (focus.in_web_area
            && text_control(&focus.role)
            && !settable(&focus.element, "AXValue")
            && (settable(&focus.element, "AXSelectedText")
                || !settable(&focus.element, "AXSelectedTextRange"))
            && flag_for("AXEditable") != Some(true))
}

fn value_can_be_replaced(element: &Cf, role: &str, web: bool) -> bool {
    if !can_replace_value(role, |name| settable(element, name)) {
        return false;
    }
    // WebKit wraps native textarea content in a group. Its selected-text
    // setter can return success without changing the DOM. Avoid rich editors.
    if web
        && role == "AXTextArea"
        && string(element, "AXSubrole").is_none()
        && attribute(element, "AXContentEditable")
            .as_ref()
            .and_then(flag)
            != Some(true)
    {
        return true;
    }
    // Replacing a whole value is appropriate for a plain field. Rich editor
    // descendants can represent formatting, links, or embedded content.
    let Some(name) = cf_string("AXChildren") else {
        return false;
    };
    match optional_attribute(element, name.raw()) {
        Ok(None) => true,
        Ok(Some(children)) => unsafe {
            children.get_type() == sys::CFArrayGetTypeID()
                && sys::CFArrayGetCount(children.raw()) == 0
        },
        Err(()) => false,
    }
}

/// A focused, editable text target captured on the main thread.
pub struct Target {
    element: Cf,
    selection: Selection,
    write: Write,
}

impl Target {
    pub fn capture() -> Capture {
        let Some(pid) = frontmost_pid() else {
            return Capture::Blocked;
        };
        Self::capture_for(pid)
    }

    pub fn capture_for(expected: i32) -> Capture {
        if frontmost_pid() != Some(expected) {
            return Capture::Blocked;
        }
        let focus = match dictation_focus() {
            Ok(Some(focus)) => focus,
            Ok(None) => return Capture::Pending(expected),
            Err(()) => return Capture::Blocked,
        };
        if pid(&focus.element) != Some(expected)
            || read_only(&focus)
            || matches!(
                focus.role.as_str(),
                "AXButton"
                    | "AXWindow"
                    | "AXApplication"
                    | "AXMenuItem"
                    | "AXSlider"
                    | "AXCheckBox"
            )
        {
            return Capture::Blocked;
        }
        let selection = Selection::read(&focus.element);
        let use_value = selection.range.is_some()
            && value_can_be_replaced(&focus.element, &focus.role, focus.in_web_area);
        let write = if use_value && focus.in_web_area {
            Write::Value { web: true }
        } else if (selection.range.is_some() || selection.marker.is_some())
            && settable(&focus.element, "AXSelectedText")
            && (!focus.in_web_area
                || settable(&focus.element, "AXValue")
                || attribute(&focus.element, "AXEditable")
                    .as_ref()
                    .and_then(flag)
                    == Some(true))
        {
            Write::Selection
        } else if use_value {
            Write::Value { web: false }
        } else {
            return Capture::Unavailable;
        };
        Capture::Target(Self {
            element: focus.element,
            selection,
            write,
        })
    }

    pub fn insert(&self, text: &str) -> bool {
        if text.is_empty() || !self.still_focused() {
            return false;
        }
        let Some(replacement) = cf_string(text) else {
            return false;
        };
        match self.write {
            Write::Selection => set(&self.element, "AXSelectedText", &replacement),
            Write::Value { web } => self.replace_value(&replacement, web),
        }
    }

    pub fn still_focused(&self) -> bool {
        dictation_focus().ok().flatten().is_some_and(|focus| {
            focus.element.equal(&self.element)
                && !read_only(&focus)
                && self.selection.matches(&Selection::read(&focus.element))
                && pid(&self.element) == frontmost_pid()
                && !secure_input()
        })
    }

    fn replace_value(&self, replacement: &Cf, web: bool) -> bool {
        let Some(range) = self.selection.range else {
            return false;
        };
        if !string(&self.element, "AXRole")
            .is_some_and(|role| value_can_be_replaced(&self.element, &role, web))
        {
            return false;
        }
        let Some(value) = attribute(&self.element, "AXValue") else {
            return false;
        };
        if value.get_type() != unsafe { sys::CFStringGetTypeID() } {
            return false;
        }
        let length = unsafe { sys::CFStringGetLength(value.raw()) };
        if range.location > length || range.length > length - range.location {
            return false;
        }
        let Some(value) =
            Cf::owned(unsafe { sys::CFStringCreateMutableCopy(ptr::null(), 0, value.raw()) })
        else {
            return false;
        };
        unsafe { sys::CFStringReplace(value.raw(), range, replacement.raw()) };
        if !self.still_focused() || !set(&self.element, "AXValue", &value) {
            return false;
        }

        let caret = sys::Range {
            location: range.location + unsafe { sys::CFStringGetLength(replacement.raw()) },
            length: 0,
        };
        if dictation_focus()
            .ok()
            .flatten()
            .is_some_and(|focus| focus.element.equal(&self.element))
            && let Some(value) = Cf::owned(unsafe {
                sys::AXValueCreate(sys::AX_RANGE, ptr::from_ref(&caret).cast::<c_void>())
            })
        {
            set(&self.element, "AXSelectedTextRange", &value);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{Selection, can_replace_value, cf_string, sys};

    #[test]
    fn failed_system_query_can_recover_only_from_the_frontmost_app() {
        let resolve =
            |system, app| super::resolve_focus(system, || app, |pid| *pid == 7, |_| false);
        assert_eq!(resolve(Err(()), Ok(Some(7))), Ok(Some(7)));
        assert_eq!(resolve(Err(()), Ok(Some(8))), Err(()));
        assert_eq!(resolve(Err(()), Ok(None)), Ok(None));
        assert_eq!(resolve(Ok(Some(8)), Ok(Some(7))), Err(()));
        assert_eq!(resolve(Ok(Some(7)), Err(())), Ok(Some(7)));
    }

    #[test]
    fn accepts_multiline_editor_with_writable_value_and_selection() {
        assert!(can_replace_value("AXTextArea", |attribute| matches!(
            attribute,
            "AXValue" | "AXSelectedTextRange"
        )));
    }

    #[test]
    fn a_selectable_readonly_editor_and_nontext_control_cannot_replace_value() {
        assert!(!can_replace_value("AXTextArea", |name| {
            name == "AXSelectedTextRange"
        }));
        assert!(!can_replace_value("AXSlider", |_| true));
    }

    #[test]
    fn unknown_or_moved_selection_cannot_receive_text() {
        let first = Selection {
            range: Some(sys::Range {
                location: 3,
                length: 0,
            }),
            marker: None,
        };
        let second = Selection {
            range: Some(sys::Range {
                location: 4,
                length: 0,
            }),
            marker: None,
        };
        assert!(first.matches(&first));
        assert!(!first.matches(&second));
        assert!(!first.matches(&Selection::default()));
        assert!(!Selection::default().matches(&Selection::default()));
    }

    #[test]
    fn marker_only_selection_must_stay_at_the_original_position() {
        let at = |marker| Selection {
            range: None,
            marker: cf_string(marker),
        };
        assert!(at("original marker").matches(&at("original marker")));
        assert!(!at("original marker").matches(&at("different marker")));
        assert!(!at("original marker").matches(&Selection::default()));
    }
}
