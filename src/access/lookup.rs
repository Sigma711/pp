use super::{
    ax::{self, Cf, cf_string},
    frontmost_pid, main_queue, message, next_sequence, secure_input, sys, trusted, with_hooks,
};
use std::{
    collections::VecDeque,
    ffi::c_void,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr,
};

const POPOVER: &str = "AXPopover";
const DICTIONARY_BUTTON: &str = "lookup.ui.open.dictionary";

// Newly activated hosts can reject AX subscriptions while starting up.
const ATTACH_DELAYS_MS: [u64; 4] = [100, 250, 500, 1000];
const DELAYS_MS: &[i64] = &[150, 200, 400, 600];

struct Pending {
    generation: usize,
    popover: Cf,
    attempt: usize,
}

pub(super) struct Lookup {
    _workspace: WorkspaceObserver,
    observation: Option<Observation>,
    attachment: usize,
    pending: Option<Pending>,
    handled: Option<Cf>,
}

impl Lookup {
    pub(super) fn new() -> Option<Self> {
        Some(Self {
            _workspace: WorkspaceObserver::attach()?,
            observation: None,
            attachment: 0,
            pending: None,
            handled: None,
        })
    }

    pub(super) fn observe_frontmost(&mut self) {
        let pid = frontmost_pid().filter(|pid| trusted() && *pid as u32 != std::process::id());
        self.attachment = next_sequence();
        if self.observation.as_ref().map(|observation| observation.pid) == pid {
            return;
        }
        self.observation = None;
        self.pending = None;
        self.handled = None;
        if let Some(pid) = pid {
            self.attach(pid, 0);
        }
    }

    fn attach(&mut self, pid: sys::Pid, attempt: usize) {
        self.observation = Observation::attach(pid);
        if self.observation.is_some() {
            return;
        }
        let Some(&delay) = ATTACH_DELAYS_MS.get(attempt) else {
            return;
        };
        let generation = self.attachment;
        crate::platform::later(delay, move || {
            with_hooks(|slot| {
                if let Some(lookup) = slot.as_mut().and_then(|hooks| hooks.lookup.as_mut())
                    && lookup.attachment == generation
                    && trusted()
                    && frontmost_pid() == Some(pid)
                {
                    lookup.attach(pid, attempt + 1);
                }
            });
        });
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
            .is_some_and(|pending| pending.popover.equal(&popover))
            || self
                .handled
                .as_ref()
                .is_some_and(|value| value.equal(&popover))
        {
            return;
        }
        self.schedule(popover, 0);
    }

    fn schedule(&mut self, popover: Cf, attempt: usize) {
        let generation = next_sequence();
        self.pending = Some(Pending {
            generation,
            popover,
            attempt,
        });
        // Give the remote dictionary view time to populate its accessibility children.
        unsafe {
            sys::dispatch_after_f(
                sys::dispatch_time(0, DELAYS_MS[attempt] * 1_000_000),
                main_queue(),
                ptr::without_provenance_mut(generation),
                process_pending,
            );
        }
    }

    fn handle(&mut self, generation: usize) -> Option<String> {
        if self.pending.as_ref()?.generation != generation {
            return None;
        }
        let Pending {
            popover, attempt, ..
        } = self.pending.take()?;
        let pid = self.observation.as_ref()?.pid;
        if !safe_app(pid) || ax::string(&popover, "AXRole").as_deref() != Some(POPOVER) {
            return None;
        }
        let source = ax::parent(&popover)?;
        if ax::pid(&source) != Some(pid) || !ax::unprotected(&source, true) {
            return None;
        }
        let text = match resolve(attempt, dictionary_contents(&popover), || {
            nonblank(ax::selection_from(&source)).or_else(|| nonblank(ax::selection()))
        }) {
            Resolution::Retry => {
                self.schedule(popover, attempt + 1);
                return None;
            }
            Resolution::Done(text) => text?,
        };
        let cancel = cf_string("AXCancel")?;
        if !safe_app(pid)
            || !can_present(unsafe { sys::AXUIElementPerformAction(popover.raw(), cancel.raw()) })
            || !safe_app(pid)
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

fn can_present(cancel_result: i32) -> bool {
    // Some hosts expose Look Up without implementing AXCancel. Never send an
    // Escape keystroke, which could dismiss an unrelated window after a focus change.
    const ACTION_UNSUPPORTED: i32 = -25206;
    const NOT_IMPLEMENTED: i32 = -25208;
    matches!(cancel_result, 0 | ACTION_UNSUPPORTED | NOT_IMPLEMENTED)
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

fn dictionary_container(role: &str) -> bool {
    matches!(
        role,
        POPOVER
            | "AXScrollArea"
            | "AXTable"
            | "AXRow"
            | "AXCell"
            | "AXGroup"
            | "AXRemoteUIElement"
            | "AXSplitGroup"
            | "AXTabGroup"
            | "AXList"
            | "AXToolbar"
    )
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
                if let Some(heading) = nonblank(ax::string(&current, "AXDescription"))
                    .or_else(|| nonblank(ax::string(&current, "AXTitle")))
                {
                    headings.push(heading);
                }
            }
            Some(role) if dictionary_container(role) => {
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

#[derive(Debug, PartialEq)]
enum Resolution {
    Retry,
    Done(Option<String>),
}

fn resolve(
    attempt: usize,
    contents: Option<Vec<String>>,
    selection: impl FnOnce() -> Option<String>,
) -> Resolution {
    if attempt + 1 < DELAYS_MS.len() && !contents.iter().flatten().any(|heading| is_word(heading)) {
        return Resolution::Retry;
    }
    Resolution::Done(contents.and_then(|headings| lookup_text(selection(), headings)))
}

fn nonblank(text: Option<String>) -> Option<String> {
    let text = text?;
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

// Whitespace alone cannot distinguish a word from a sentence in Chinese or Japanese.
fn is_word(text: &str) -> bool {
    if text.chars().take(65).count() > 64 || !text.chars().any(char::is_alphabetic) {
        return false;
    }
    text.split(['-', '’', '\'']).all(|part| {
        let Some(value) = cf_string(part) else {
            return false;
        };
        let range = sys::Range {
            location: 0,
            length: unsafe { sys::CFStringGetLength(value.raw()) },
        };
        const UNIT_WORD: usize = 0;
        let Some(tokenizer) = Cf::owned(unsafe {
            sys::CFStringTokenizerCreate(ptr::null(), value.raw(), range, UNIT_WORD, ptr::null())
        }) else {
            return false;
        };
        unsafe {
            sys::CFStringTokenizerAdvanceToNextToken(tokenizer.raw()) != 0
                && sys::CFStringTokenizerGetCurrentTokenRange(tokenizer.raw()) == range
        }
    })
}

fn lookup_text(selection: Option<String>, headings: Vec<String>) -> Option<String> {
    if let Some(selection) = selection.filter(|word| is_word(word))
        && (headings.is_empty()
            || headings
                .iter()
                .any(|heading| case_insensitive_equal(heading, &selection)))
    {
        return Some(selection);
    }
    headings.into_iter().find(|word| is_word(word))
}

fn case_insensitive_equal(left: &str, right: &str) -> bool {
    let (Some(left), Some(right)) = (cf_string(left), cf_string(right)) else {
        return false;
    };
    unsafe { sys::CFStringCompare(left.raw(), right.raw(), sys::COMPARE_CASE_INSENSITIVE) == 0 }
}

unsafe extern "C" fn activated(_: sys::Ref, _: sys::Ref, _: sys::Ref) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // Defer past activation so the host can finish registering its AX server.
        unsafe { sys::dispatch_async_f(main_queue(), ptr::null_mut(), observe_frontmost) };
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
    use super::*;

    #[test]
    fn follows_remote_view_containers_but_stops_at_editable_content() {
        assert!(dictionary_container("AXRemoteUIElement"));
        assert!(dictionary_container("AXSplitGroup"));
        assert!(!dictionary_container("AXTextField"));
        assert!(!dictionary_container("AXSecureTextField"));
        assert!(!dictionary_container("AXWebArea"));
    }

    #[test]
    fn still_shows_a_verified_lookup_when_dismissal_is_unsupported() {
        assert!(can_present(0));
        assert!(can_present(-25206));
        assert!(can_present(-25208));
        assert!(!can_present(-25202)); // stale element
        assert!(!can_present(-25204)); // cannot complete
    }

    #[test]
    fn waits_for_the_dictionary_before_using_a_selection() {
        let mut checks = Vec::new();
        let mut attempt = 0;
        for contents in [
            None,
            Some(vec![]),
            Some(vec!["Loading dictionary…".into()]),
            Some(vec!["planet".into()]),
        ] {
            match resolve(attempt, contents, || Some("unrelated".into())) {
                Resolution::Retry => attempt += 1,
                Resolution::Done(result) => checks.push(result),
            }
        }
        assert_eq!(checks, vec![Some("planet".to_owned())]);
        assert_eq!(
            resolve(DELAYS_MS.len() - 1, None, || panic!("unrelated popover")),
            Resolution::Done(None)
        );
        assert_eq!(
            resolve(DELAYS_MS.len() - 1, Some(vec![]), || Some("planet".into())),
            Resolution::Done(Some("planet".into()))
        );
    }

    #[test]
    fn lookup_does_not_translate_a_passage_while_waiting_for_a_word() {
        assert_eq!(lookup_text(Some("今天我在图书馆看书".into()), vec![]), None);
        for word in ["学习", "self-esteem", "l’amour", "café", "हिन्दी"] {
            assert_eq!(
                lookup_text(Some(word.into()), vec![]).as_deref(),
                Some(word)
            );
        }
        assert_eq!(
            lookup_text(Some("selected several words".into()), vec![]),
            None
        );
        assert_eq!(
            lookup_text(None, vec!["full paragraph here".into(), "word".into()]),
            Some("word".into())
        );
        assert_eq!(
            lookup_text(Some("selected text".into()), vec!["selected text".into()]),
            None
        );
    }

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
