use crate::{
    access, lifecycle,
    platform::{call, enabled, read, t},
    update, voice,
};
use serde::Serialize;

pub fn languages() -> impl Iterator<Item = (&'static str, &'static str)> {
    include_str!("../assets/languages.tsv")
        .lines()
        .filter_map(|line| line.split_once('\t'))
}

pub fn target() -> (&'static str, &'static str) {
    let code = read("target");
    languages()
        .find(|item| item.0 == code)
        .unwrap_or(("zh", "Chinese"))
}
pub fn locale() -> String {
    let code = read("voice");
    if code.is_empty() {
        "zh-CN".into()
    } else {
        code
    }
}
pub fn label((code, name): (&str, &str)) -> String {
    let key = if code == "zh-TR" { "zh-Hant" } else { code };
    let value = call("label", key, "");
    if value.is_empty() { name.into() } else { value }
}

#[derive(Default, Serialize)]
struct Item {
    title: String,
    action: String,
    state: i32,
    enabled: bool,
    children: Vec<Item>,
}
impl Item {
    fn new(title: String, action: &str) -> Self {
        Self {
            title,
            action: action.into(),
            enabled: true,
            ..Self::default()
        }
    }
    fn checked(mut self, value: bool) -> Self {
        self.state = i32::from(value);
        self
    }
    fn active(mut self, value: bool) -> Self {
        self.enabled = value;
        self
    }
    fn group(title: String, children: Vec<Item>) -> Self {
        Self {
            children,
            ..Self::new(title, "")
        }
    }
}
fn item(key: &str, action: &str) -> Item {
    Item::new(t(key), action)
}

fn preferences(items: &mut Vec<Item>) {
    let selected = target();
    let destination = label(selected);
    let mut targets: Vec<_> = languages()
        .map(|pair| Item::new(label(pair), &format!("target:{}", pair.0)).checked(pair == selected))
        .collect();
    targets.sort_by(|a, b| a.title.cmp(&b.title));
    items.push(Item::group(
        call("t", "Translate to %@", &destination),
        targets,
    ));
    let current = locale();
    let mut voices: Vec<_> = voice::locales()
        .into_iter()
        .map(|code| {
            Item::new(label((&code, &code)), &format!("voice:{code}"))
                .checked(code.replace('_', "-") == current.replace('_', "-"))
        })
        .collect();
    voices.sort_by(|a, b| a.title.cmp(&b.title));
    items.push(Item::group(
        call("t", "Dictation Language · %@", &label((&current, &current))),
        voices,
    ));
    let translated = enabled("translated");
    items.push(item("Dictate Without Translating", "translated:0").checked(!translated));
    items.push(
        Item::new(
            call("t", "Dictate and Translate to %@", &destination),
            "translated:1",
        )
        .checked(translated),
    );
    items.push(Item::default());
    items.push(
        item("Use Previous Context in Long Texts", "context")
            .checked(!enabled("independentChunks")),
    );
    let interface = read("interfaceLanguage");
    let options = ["", "en", "zh-Hans", "zh-Hant", "es", "fr"]
        .into_iter()
        .map(|code| {
            let name = if code.is_empty() {
                t("System Default")
            } else {
                call("selfName", code, "")
            };
            Item::new(name, &format!("interfaceLanguage:{code}")).checked(code == interface)
        })
        .collect();
    items.push(Item::group(t("Interface Language"), options));
}

pub fn check() -> bool {
    let mut items = vec![];
    preferences(&mut items);
    for (text, action, active) in update::actions(true) {
        items.push(Item::new(text, action).active(active));
    }
    call("validateMenu", &serde_json::to_string(&items).unwrap(), "") == "1"
}

pub fn render(message: Option<String>, busy: bool, unsent: bool, installed: bool) {
    let mut items = vec![];
    if let Some(text) = message {
        items.push(Item::new(text, "").active(false))
    }
    if busy {
        items.push(item("Cancel Dictation", "close"))
    }
    if unsent {
        items.push(item("Copy Uninserted Text", "copy"));
        items.push(item("Discard Uninserted Text", "discard"));
    }
    items.push(item("Translate Clipboard", "clipboard").active(!busy));
    if !voice::authorized() {
        items.push(item("Allow Microphone & Speech Recognition…", "authorize"))
    }
    items.push(if !access::trusted() {
        item("Allow Accessibility Access…", "access")
    } else if installed {
        item("Look Up Enabled · F5 to Dictate", "").active(false)
    } else {
        item("Reconnect F5", "connect")
    });
    items.push(if lifecycle::mapping_enabled() {
        item("Restore Microphone Key", "restore")
    } else {
        item("Remap Microphone Key to F5…", "map").active(installed)
    });
    items.push(Item::default());
    preferences(&mut items);
    let login = lifecycle::login_status();
    let mut toggle = item("Open at Login", "login").active(!busy);
    toggle.state = if login == 2 { -1 } else { login };
    items.push(toggle);
    if login == 2 {
        items.push(item("Open Login Items…", "settings"))
    }
    items.push(Item::default());
    for (title, action, active) in update::actions(!busy && !unsent) {
        items.push(Item::new(title, action).active(active));
    }
    items.push(
        Item::group(
            t("Uninstall PP"),
            vec![item("Move to Trash and Clear Settings", "remove")],
        )
        .active(!busy && !update::downloading()),
    );
    items.push(item("Quit PP", "exit"));
    if update::installing() {
        for entry in &mut items {
            entry.enabled = false;
        }
    }
    call("menu", &serde_json::to_string(&items).unwrap(), "");
}

#[test]
fn unique_language_codes() {
    let codes: std::collections::HashSet<_> = languages().map(|pair| pair.0).collect();
    assert_eq!(codes.len(), 102);
    assert!(codes.contains("zh-TR"));
}
