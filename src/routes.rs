//! Translation rules are local preferences. A fixed target takes precedence until
//! the user switches back to language rules or edits a rule.
use crate::{
    menu::languages,
    platform::{call, read},
};
use std::collections::BTreeMap;

pub struct Routes(pub BTreeMap<String, String>);
impl Default for Routes {
    fn default() -> Self {
        Self(BTreeMap::from([
            ("*".into(), "zh".into()),
            ("zh".into(), "en".into()),
        ]))
    }
}
impl Routes {
    pub fn load() -> Self {
        serde_json::from_str::<BTreeMap<String, String>>(&read("routes"))
            .ok()
            .filter(|map| map.contains_key("*"))
            .map(Self)
            .unwrap_or_default()
    }

    fn resolve(&self, source: &str) -> &str {
        let base = source.split(['-', '_']).next().unwrap_or_default();
        self.0
            .get(source)
            .or_else(|| self.0.get(base))
            .or_else(|| self.0.get("*"))
            .map_or("zh", String::as_str)
    }

    fn change(&mut self, source: &str, target: &str) -> bool {
        if source != "*" && !languages().any(|(code, _)| code == source) {
            return false;
        }
        if target.is_empty() && source != "*" {
            return self.0.remove(source).is_some();
        }
        if !languages().any(|(code, _)| code == target) {
            return false;
        }
        self.0.insert(source.into(), target.into());
        true
    }
}

pub fn edit(rule: &str) {
    let mut rules = Routes::load();
    if let Some((source, target)) = rule.split_once(':')
        && rules.change(source, target)
    {
        call("write", "routes", &serde_json::to_string(&rules.0).unwrap());
        call("write", "target", "");
    }
}

pub fn fixed() -> Option<(&'static str, &'static str)> {
    let selected = read("target");
    languages().find(|(code, _)| *code == selected)
}

pub fn destination(source: &str) -> (&'static str, &'static str) {
    fixed().unwrap_or_else(|| {
        let rules = Routes::load();
        let target = rules.resolve(source);
        languages()
            .find(|(code, _)| *code == target)
            .unwrap_or(("zh", "Chinese"))
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chinese_in_both_scripts_goes_to_english_other_languages_go_to_chinese() {
        let rules = Routes::default();
        for source in ["zh", "zh-Hans", "zh-Hant", "zh-TR", "zh_CN"] {
            assert_eq!(rules.resolve(source), "en");
        }
        for source in ["en-US", "es", "ja", "fr", "und", ""] {
            assert_eq!(rules.resolve(source), "zh");
        }
    }

    #[test]
    fn overrides_follow_language_not_region_and_can_be_removed() {
        let mut rules = Routes::default();
        assert!(rules.change("fr", "es"));
        assert!(rules.change("*", "it"));
        assert_eq!(rules.resolve("fr-CA"), "es");
        assert_eq!(rules.resolve("en"), "it");
        assert_eq!(rules.resolve("zh"), "en");
        assert!(rules.change("fr", ""));
        assert_eq!(rules.resolve("fr"), "it");
        assert!(!rules.change("*", ""));
        assert!(!rules.change("fr", "unknown"));
    }
}
