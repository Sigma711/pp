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
    enabled: bool,
}
impl Item {
    fn new(title: String, action: &str) -> Self {
        Self {
            title,
            action: action.into(),
            enabled: true,
        }
    }
    fn active(mut self, value: bool) -> Self {
        self.enabled = value;
        self
    }
}
fn item(key: &str, action: &str) -> Item {
    Item::new(t(key), action)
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
    let items = main_items(false, false, 0, false);
    call("validateMenu", &serde_json::to_string(&items).unwrap(), "") == "1"
        && call("validatePreferences", &preferences(false, false), "") == "1"
}

fn preferences(busy: bool, installed: bool) -> String {
    fn option(code: &str, name: String) -> serde_json::Value {
        serde_json::json!({"code": code, "name": name})
    }

    let current = locale();
    let mut voices = voice::locales();
    let current_voice = voices
        .iter()
        .find(|code| code.replace('_', "-") == current.replace('_', "-"))
        .cloned()
        .unwrap_or_else(|| {
            voices.push(current.clone());
            current.clone()
        });
    let mut voices: Vec<_> = voices
        .into_iter()
        .map(|code| (label((&code, &code)), code))
        .collect();
    voices.sort();
    let voices: Vec<_> = voices
        .into_iter()
        .map(|(name, code)| option(&code, name))
        .collect();

    let interface_options: Vec<_> = std::iter::once("")
        .chain(call("locales", "", "").split_terminator(','))
        .map(|code| {
            let name = if code.is_empty() {
                t("System Default")
            } else {
                call("selfName", code, "")
            };
            option(code, name)
        })
        .collect();
    let interface = read("interfaceLanguage");

    let (frequency, automatic) = update::settings();
    let mut languages: Vec<_> = languages().map(|pair| (label(pair), pair.0)).collect();
    languages.sort();
    let languages: Vec<_> = languages
        .into_iter()
        .map(|(name, code)| option(code, name))
        .collect();
    serde_json::json!({
        "languages": languages,
        "routes": routes::Routes::load().0,
        "target": routes::fixed().map_or("", |(code, _)| code),
        "useContext": !enabled("independentChunks"),
        "voices": voices,
        "voice": current_voice,
        "dictationTarget": label(routes::destination(&current)),
        "translateDictation": enabled("translated"),
        "mapping": lifecycle::mapping_enabled(),
        "accessibility": access::trusted(),
        "connected": installed,
        "audioAllowed": voice::authorized(),
        "interfaceOptions": interface_options,
        "interfaceCode": if interface_options.iter().any(|option| option["code"] == interface) { interface } else { String::new() },
        "canRemove": !busy && !update::downloading(),
        "login": lifecycle::login_status(),
        "busy": busy,
        "frequency": frequency,
        "automatic": automatic,
        "shortcut": call("shortcutLabel", "selection", ""),
        "dictationFinishShortcut": call("shortcutLabel", "dictation.finish", ""),
        "clipboardShortcut": call("shortcutLabel", "clipboard", "")
    }).to_string()
}

pub fn show_preferences(busy: bool, installed: bool, mode: &str) {
    call("preferences", &preferences(busy, installed), mode);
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
        let expected = if count == 0 {
            vec![
                "selection",
                "clipboard",
                "preferences",
                "update.about",
                "exit",
            ]
        } else {
            vec![
                "selection",
                "clipboard",
                "closeAll",
                "preferences",
                "update.about",
                "exit",
            ]
        };
        assert_eq!(actions, expected);
    }
}

#[test]
fn unique_language_codes() {
    let codes: std::collections::HashSet<_> = languages().map(|pair| pair.0).collect();
    assert_eq!(codes.len(), 102);
    assert!(codes.contains("zh-TR"));
}
