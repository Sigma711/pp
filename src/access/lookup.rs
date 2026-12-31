use super::{
    ax::{self, Cf, cf_string},
    frontmost_pid, main_queue, main_thread, message, next_sequence, secure_input, sys, trusted,
    with_hooks,
};
use std::{
    collections::VecDeque,
    ffi::c_void,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr,
};

const POPOVER: &str = "AXPopover";
const DICTIONARY_BUTTON: &str = "lookup.ui.open.dictionary";

pub(super) struct Lookup {
    _workspace: WorkspaceObserver,
    observation: Option<Observation>,
    pending: Option<(usize, Cf)>,
    handled: Option<Cf>,
}

impl Lookup {
    pub(super) fn new() -> Option<Self> {
        Some(Self {
            _workspace: WorkspaceObserver::attach()?,
            observation: None,
            pending: None,
            handled: None,
        })
    }

    pub(super) fn observe_frontmost(&mut self) {
        let pid = frontmost_pid().filter(|pid| trusted() && *pid as u32 != std::process::id());
        if self.observation.as_ref().map(|observation| observation.pid) == pid {
            return;
        }
        self.observation = None;
        self.pending = None;
        self.handled = None;
        self.observation = pid.and_then(Observation::attach);
    }

    fn popover_appeared(&mut self, element: Cf) {
        let Some(pid) = self.observation.as_ref().map(|observation| observation.pid) else {
            return;
        };
        if !safe_app(pid) || ax::pid(&element) != Some(pid) {
            return;
        }
        let Some(popover) = enclosing_popover(element) else {
            return;
        };
        if self
            .pending
            .as_ref()
            .is_some_and(|(_, value)| value.equal(&popover))
            || self
                .handled
                .as_ref()
                .is_some_and(|value| value.equal(&popover))
        {
            return;
        }
        let generation = next_sequence();
        self.pending = Some((generation, popover));
        // Give the remote dictionary view time to populate its accessibility children.
        unsafe {
            sys::dispatch_after_f(
                sys::dispatch_time(0, 150_000_000),
                main_queue(),
                ptr::without_provenance_mut(generation),
                process_pending,
            );
        }
    }

    fn handle(&mut self, generation: usize) -> Option<String> {
        if self.pending.as_ref()?.0 != generation {
            return None;
        }
        let (_, popover) = self.pending.take()?;
        let pid = self.observation.as_ref()?.pid;
        if !safe_app(pid) || ax::string(&popover, "AXRole").as_deref() != Some(POPOVER) {
            return None;
        }
        let source = ax::parent(&popover)?;
        if ax::pid(&source) != Some(pid) || !ax::unprotected(&source, true) {
            return None;
        }
        let headings = dictionary_contents(&popover)?;
        let selection = nonblank(ax::string(&source, "AXSelectedText")).or_else(ax::selection);
        let text = lookup_text(selection, headings)?;
        let cancel = cf_string("AXCancel")?;
        if secure_input()
            || frontmost_pid() != Some(pid)
            || unsafe { sys::AXUIElementPerformAction(popover.raw(), cancel.raw()) } != 0
        {
            return None;
        }
        self.handled = Some(popover);
        Some(text)
    }
}

struct WorkspaceObserver {
    center: sys::Ref,
    object: sys::Ref,
}

impl WorkspaceObserver {
    fn attach() -> Option<Self> {
        use sys::Ref;
        unsafe {
            let selector = sys::sel_registerName(c"ppWorkspaceActivated:".as_ptr());
            let mut class = sys::objc_getClass(c"PPWorkspaceActivationObserver".as_ptr());
            if class.is_null() {
                let base = sys::objc_getClass(c"NSObject".as_ptr());
                class =
                    sys::objc_allocateClassPair(base, c"PPWorkspaceActivationObserver".as_ptr(), 0);
                if class.is_null() {
                    return None;
                }
                if !sys::class_addMethod(class, selector, activated, c"v@:@".as_ptr()) {
                    sys::objc_disposeClassPair(class);
                    return None;
                }
                sys::objc_registerClassPair(class);
            }
            let workspace_class = sys::objc_getClass(c"NSWorkspace".as_ptr());
            let workspace = message!(
                unsafe extern "C" fn(Ref, Ref) -> Ref,
                workspace_class,
                c"sharedWorkspace"
            );
            let center = message!(
                unsafe extern "C" fn(Ref, Ref) -> Ref,
                workspace,
                c"notificationCenter"
            );
            if center.is_null() {
                return None;
            }
            let object = message!(unsafe extern "C" fn(Ref, Ref) -> Ref, class, c"new");
            if object.is_null() {
                return None;
            }
            message!(
                unsafe extern "C" fn(Ref, Ref, Ref, Ref, Ref, Ref),
                center,
                c"addObserver:selector:name:object:",
                object,
                selector,
                sys::NSWorkspaceDidActivateApplicationNotification,
                ptr::null()
            );
            Some(Self { center, object })
        }
    }
}

impl Drop for WorkspaceObserver {
    fn drop(&mut self) {
        use sys::Ref;
        unsafe {
            message!(
                unsafe extern "C" fn(Ref, Ref, Ref),
                self.center,
                c"removeObserver:",
                self.object
            );
            sys::objc_release(self.object);
        }
    }
}

struct Observation {
    observer: Cf,
    pid: sys::Pid,
}

impl Observation {
    fn attach(pid: sys::Pid) -> Option<Self> {
        let observer =
            ax::from_ax_output(|value| unsafe { sys::AXObserverCreate(pid, observed, value) })?;
        let app = Cf::owned(unsafe { sys::AXUIElementCreateApplication(pid) })?;
        let mut added = false;
        for name in ["AXCreated", "AXFocusedUIElementChanged", "AXWindowCreated"] {
            let notification = cf_string(name)?;
            added |= unsafe {
                sys::AXObserverAddNotification(
                    observer.raw(),
                    app.raw(),
                    notification.raw(),
                    ptr::null_mut(),
                ) == 0
            };
        }
        if !added {
            return None;
        }
        unsafe {
            sys::CFRunLoopAddSource(
                sys::CFRunLoopGetMain(),
                sys::AXObserverGetRunLoopSource(observer.raw()),
                sys::kCFRunLoopCommonModes,
            );
        }
        Some(Self { observer, pid })
    }
}

impl Drop for Observation {
    fn drop(&mut self) {
        unsafe {
            sys::CFRunLoopRemoveSource(
                sys::CFRunLoopGetMain(),
                sys::AXObserverGetRunLoopSource(self.observer.raw()),
                sys::kCFRunLoopCommonModes,
            );
        }
    }
}

fn safe_app(pid: sys::Pid) -> bool {
    trusted() && !secure_input() && frontmost_pid() == Some(pid)
}

fn enclosing_popover(mut element: Cf) -> Option<Cf> {
    for _ in 0..10 {
        match ax::string(&element, "AXRole").as_deref() {
            Some(POPOVER) => return Some(element),
            Some("AXWindow" | "AXApplication") => return None,
            _ => element = ax::parent(&element)?,
        }
    }
    None
}

fn dictionary_contents(popover: &Cf) -> Option<Vec<String>> {
    let mut queue = VecDeque::from([Cf::retained(popover.raw())?]);
    let mut headings = Vec::new();
    let mut found_button = false;
    for _ in 0..100 {
        let Some(current) = queue.pop_front() else {
            break;
        };
        match ax::string(&current, "AXRole").as_deref() {
            Some("AXButton")
                if ax::string(&current, "AXIdentifier").as_deref() == Some(DICTIONARY_BUTTON) =>
            {
                found_button = true;
            }
            Some("AXWebArea") => {
                if let Some(heading) = nonblank(ax::string(&current, "AXDescription")) {
                    headings.push(heading);
                }
            }
            Some(POPOVER | "AXScrollArea" | "AXTable" | "AXRow" | "AXCell" | "AXGroup") => {
                if let Some(children) = ax::attribute(&current, "AXChildren")
                    .filter(|value| value.get_type() == unsafe { sys::CFArrayGetTypeID() })
                {
                    let count = unsafe { sys::CFArrayGetCount(children.raw()) }.min(30);
                    queue.extend((0..count).filter_map(|index| {
                        let child = unsafe { sys::CFArrayGetValueAtIndex(children.raw(), index) };
                        Cf::retained(child).filter(ax::is_element)
                    }));
                }
            }
            _ => {}
        }
    }
    found_button.then_some(headings)
}

fn nonblank(text: Option<String>) -> Option<String> {
    let text = text?;
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn lookup_text(selection: Option<String>, headings: Vec<String>) -> Option<String> {
    if let Some(selection) = selection
        && (headings.is_empty()
            || headings
                .iter()
                .any(|heading| case_insensitive_equal(heading, &selection)))
    {
        return Some(selection);
    }
    headings.into_iter().next()
}

fn case_insensitive_equal(left: &str, right: &str) -> bool {
    let (Some(left), Some(right)) = (cf_string(left), cf_string(right)) else {
        return false;
    };
    unsafe { sys::CFStringCompare(left.raw(), right.raw(), sys::COMPARE_CASE_INSENSITIVE) == 0 }
}

unsafe extern "C" fn activated(_: sys::Ref, _: sys::Ref, _: sys::Ref) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if main_thread() {
            observe_frontmost(ptr::null_mut());
        } else {
            unsafe { sys::dispatch_async_f(main_queue(), ptr::null_mut(), observe_frontmost) };
        }
    }));
}

extern "C" fn observe_frontmost(_: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        with_hooks(|slot| {
            if let Some(lookup) = slot.as_mut().and_then(|hooks| hooks.lookup.as_mut()) {
                lookup.observe_frontmost();
            }
        });
    }));
}

unsafe extern "C" fn observed(observer: sys::Ref, element: sys::Ref, _: sys::Ref, _: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        with_hooks(|slot| {
            let Some(lookup) = slot.as_mut().and_then(|hooks| hooks.lookup.as_mut()) else {
                return;
            };
            if lookup
                .observation
                .as_ref()
                .is_some_and(|current| current.observer.raw() == observer)
                && let Some(element) = Cf::retained(element)
            {
                lookup.popover_appeared(element);
            }
        });
    }));
}

unsafe extern "C" fn process_pending(context: *mut c_void) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let translated = with_hooks(|slot| {
            let hooks = slot.as_mut()?;
            let text = hooks.lookup.as_mut()?.handle(context.addr())?;
            Some((hooks.on_lookup, text))
        })
        .flatten();
        if let Some((action, text)) = translated {
            action(text);
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::lookup_text;

    #[test]
    fn preserves_a_selection_matching_a_dictionary_heading() {
        let title = "ÉLAN".to_owned();
        assert_eq!(
            lookup_text(Some(title.clone()), vec!["élan".into()]),
            Some(title),
        );
    }

    #[test]
    fn prefers_the_dictionary_heading_when_the_selection_is_unrelated() {
        assert_eq!(
            lookup_text(
                Some("another word".into()),
                vec!["lookup".into(), "other".into()]
            ),
            Some("lookup".into()),
        );
        assert_eq!(
            lookup_text(Some("selection".into()), vec![]),
            Some("selection".into())
        );
        assert_eq!(lookup_text(None, vec![]), None);
    }
}
