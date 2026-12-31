use crate::{
    access, lifecycle,
    platform::{call, enabled, read, t},
    routes, update, voice,
};
use serde::Serialize;

pub fn languages() -> impl Iterator<Item = (&'static str, &'static str)> {
    include_str!("../assets/languages.tsv")
        .lines()
        .filter_map(|line| line.split_once('\t'))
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
    let destination = label(routes::destination(&locale()));
    let mut dictation = vec![];
    let current = locale();
    let mut voices: Vec<_> = voice::locales()
        .into_iter()
        .map(|code| {
            Item::new(label((&code, &code)), &format!("voice:{code}"))
                .checked(code.replace('_', "-") == current.replace('_', "-"))
        })
        .collect();
    voices.sort_by(|a, b| a.title.cmp(&b.title));
    dictation.push(Item::group(
        call("t", "Dictation Language · %@", &label((&current, &current))),
        voices,
    ));
    let translated = enabled("translated");
    dictation.push(item("Dictate Without Translating", "translated:0").checked(!translated));
    dictation.push(
        Item::new(
            call("t", "Dictate and Translate to %@", &destination),
            "translated:1",
        )
        .checked(translated),
    );
    dictation.push(if lifecycle::mapping_enabled() {
        item("Restore Microphone Key", "restore")
    } else {
        item("Remap Microphone Key to F5…", "map")
    });
    items.push(Item::group(t("Dictation"), dictation));

    items.push(
        item("Use Previous Context in Long Texts", "context")
            .checked(!enabled("independentChunks")),
    );
    let interface = read("interfaceLanguage");
    let locales = call("locales", "", "");
    let options = std::iter::once("")
        .chain(locales.split_terminator(','))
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

fn main_items(busy: bool, unsent: bool, count: usize, available: bool) -> Vec<Item> {
    let mut items = vec![];
    if busy {
        items.push(item("Cancel Dictation", "close"));
    }
    if unsent {
        items.push(item("Copy Uninserted Text", "copy"));
        items.push(item("Discard Uninserted Text", "discard"));
    }
    items.push(item("Translate Selected Text", "selection").active(!busy));
    items.push(item("Translate Clipboard", "clipboard").active(!busy));
    let selected = routes::fixed();
    let mut targets: Vec<_> = languages()
        .map(|pair| {
            Item::new(label(pair), &format!("target:{}", pair.0)).checked(Some(pair) == selected)
        })
        .collect();
    targets.sort_by(|a, b| a.title.cmp(&b.title));
    targets.insert(0, Item::default());
    targets.insert(0, item("Automatic", "target:").checked(selected.is_none()));
    items.push(Item::group(
        call(
            "t",
            "Translate to %@",
            &selected.map(label).unwrap_or_else(|| t("Automatic")),
        ),
        targets,
    ));
    if count > 0 {
        items.push(item("Close All Translations", "closeAll"));
    }
    items.push(Item::default());
    items.push(item("Settings", "preferences"));
    let mut about = item("About PP", "update.about");
    if available {
        about.title.push_str("  •");
    }
    items.push(about);
    items.push(Item::default());
    items.push(item("Quit PP", "exit"));
    items
}

pub fn check() -> bool {
    let mut settings = vec![];
    preferences(&mut settings);
    let mut items = main_items(false, false, 0, false);
    items.extend(settings);
    call("validateMenu", &serde_json::to_string(&items).unwrap(), "") == "1"
}

pub fn show_preferences(busy: bool, installed: bool, mode: &str) {
    let mut settings = vec![];
    preferences(&mut settings);

    let mut permissions = vec![if !access::trusted() {
        item("Allow Accessibility Access…", "access")
    } else if installed {
        item("Look Up Enabled · F5 to Dictate", "").active(false)
    } else {
        item("Reconnect F5", "connect")
    }];
    if !voice::authorized() {
        permissions.push(item("Allow Microphone & Speech Recognition…", "authorize"))
    }
    settings.push(Item::group(t("Permissions"), permissions));
    let login = lifecycle::login_status();
    settings.push(Item::default());
    settings.push(
        Item::group(
            t("Uninstall PP"),
            vec![item("Move to Trash and Clear Settings", "remove")],
        )
        .active(!busy && !update::downloading()),
    );
    let (frequency, automatic) = update::settings();
    let mut languages: Vec<_> = languages().map(|pair| (label(pair), pair.0)).collect();
    languages.sort();
    let languages: Vec<_> = languages
        .into_iter()
        .map(|(name, code)| serde_json::json!({"code":code,"name":name}))
        .collect();
    let data = serde_json::json!({
        "settings":settings,"languages":languages,"routes":routes::Routes::load().0,
        "login":login,"busy":busy,"frequency":frequency,"automatic":automatic,
        "shortcut":call("shortcutLabel","","")
    });
    call("preferences", &data.to_string(), mode);
}

pub fn render(busy: bool, unsent: bool) {
    let count = call("count", "", "").parse().unwrap_or_default();
    let mut items = main_items(busy, unsent, count, update::has_update());
    if update::installing() {
        for entry in &mut items {
            entry.enabled = false;
        }
    }
    call("menu", &serde_json::to_string(&items).unwrap(), "");
}

#[test]
fn menu_keeps_update_status_out_and_shows_close_all_only_with_cards() {
    for count in [0, 1, 4] {
        let items = main_items(false, false, count, true);
        let actions: Vec<_> = items
            .iter()
            .map(|i| i.action.as_str())
            .filter(|s| !s.is_empty())
            .collect();
        assert_eq!(actions.contains(&"closeAll"), count > 0);
        assert_eq!(
            actions.iter().filter(|s| s.starts_with("update.")).count(),
            1
        );
        assert_eq!(&actions[..2], &["selection", "clipboard"]);
    }
}

#[test]
fn unique_language_codes() {
    let codes: std::collections::HashSet<_> = languages().map(|pair| pair.0).collect();
    assert_eq!(codes.len(), 102);
    assert!(codes.contains("zh-TR"));
}
