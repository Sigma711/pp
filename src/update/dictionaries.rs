//! Optional offline dictionaries. Sizes and digests come from the signed app.
use super::{Stamp, download};
use crate::{
    menu::languages,
    platform::{call, on_main},
};
use serde::Deserialize;
use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, LazyLock, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

pub(crate) const BUNDLED: [&str; 8] = ["zh", "en", "es", "fr", "pt", "ru", "ja", "ko"];
fn codes() -> impl Iterator<Item = &'static str> {
    languages()
        .map(|(lang, _)| lang)
        .filter(|code| !code.contains('-'))
}
pub(crate) fn canonical(locale: &str) -> Option<&'static str> {
    let base = locale.split(['-', '_']).next()?;
    codes().find(|&code| code == base)
}

const FOLDER: &str = "pp-dictionaries-v1";
static ROOT: OnceLock<PathBuf> = OnceLock::new();
static INDEX: OnceLock<BTreeMap<String, Pack>> = OnceLock::new();
#[derive(Deserialize)]
struct Pack {
    size: u64,
    sha256: String,
}

// Check the hash on a worker, once per file identity. A failed check also
// invalidates the Settings row so the same language can be downloaded again.
type Checks = HashMap<PathBuf, (Stamp, bool)>;
static CHECKS: LazyLock<Mutex<Checks>> = LazyLock::new(Mutex::default);
impl Pack {
    fn verify(&self, path: &Path) -> bool {
        let Some(stamp) = Stamp::read(path) else {
            return false;
        };
        if let Some(valid) = self.cached(path, &stamp) {
            return valid;
        }
        let valid = download::digest(path).as_deref() == Some(self.sha256.as_str());
        if Stamp::read(path) != Some(stamp.clone()) {
            return false;
        }
        if let Ok(mut cache) = CHECKS.lock() {
            cache.insert(path.to_owned(), (stamp, valid));
        }
        valid
    }
    fn cached(&self, path: &Path, stamp: &Stamp) -> Option<bool> {
        let cache = CHECKS.lock().ok()?;
        let (original, valid) = cache.get(path)?;
        (original == stamp).then_some(*valid)
    }
}

fn load(path: &Path) -> BTreeMap<String, Pack> {
    let mut packs: BTreeMap<String, Pack> = fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    packs.retain(|key, pack| {
        canonical(key) == Some(key.as_str())
            && !BUNDLED.contains(&key.as_str())
            && (8..=1_000_000_000).contains(&pack.size)
            && pack.sha256.len() == 64
            && pack.sha256.bytes().all(|b| b.is_ascii_hexdigit())
    });
    packs
}

fn catalog() -> &'static BTreeMap<String, Pack> {
    INDEX.get_or_init(|| load(&crate::engine().join("dictionaries/catalog.json")))
}

pub(crate) fn extra_codes() -> impl Iterator<Item = &'static str> {
    catalog().keys().map(String::as_str)
}

pub(crate) fn initialize(support: &Path) {
    let _ = ROOT.set(support.join(FOLDER));
}

fn file(code: &str) -> Option<PathBuf> {
    let root = ROOT.get()?;
    if !root.symlink_metadata().ok()?.is_dir() {
        return None;
    }
    let path = root.join(format!("{code}.bin"));
    path.symlink_metadata().ok()?.is_file().then_some(path)
}

pub(crate) fn verified(code: &str) -> Option<PathBuf> {
    let path = installed(code)?;
    catalog().get(code)?.verify(&path).then_some(path)
}

fn installed(code: &str) -> Option<PathBuf> {
    let pack = catalog().get(code)?;
    let path = file(code)?;
    let stamp = Stamp::read(&path)?;
    (path.metadata().ok()?.len() == pack.size && pack.cached(&path, &stamp) != Some(false))
        .then_some(path)
}

pub(crate) fn cleanup(support: &Path) {
    let root = support.join(FOLDER);
    if !root.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return;
    }
    for code in codes().filter(|c| !BUNDLED.contains(c)) {
        let _ = fs::remove_file(root.join(format!("{code}.bin")));
    }
    let _ = fs::remove_dir(root);
}

#[derive(Default)]
struct State {
    active: HashMap<&'static str, Arc<AtomicBool>>,
    failed: HashSet<&'static str>,
}
thread_local! {static STATE:RefCell<State>=RefCell::default();}
pub(super) fn downloading() -> bool {
    STATE.with_borrow(|s| !s.active.is_empty())
}
pub(super) fn cancel() {
    STATE.with_borrow(|s| {
        for flag in s.active.values() {
            flag.store(true, Ordering::Release);
        }
    });
}

fn render() {
    let rows = STATE.with_borrow(|s| {
        codes()
            .filter_map(|code| {
                let state = if BUNDLED.contains(&code) {
                    "bundled"
                } else if s.active.contains_key(code) {
                    "downloading"
                } else if s.failed.contains(code) {
                    "failed"
                } else if installed(code).is_some() {
                    "installed"
                } else if catalog().contains_key(code) {
                    "available"
                } else {
                    return None;
                };
                let size = catalog().get(code).map(|p| p.size);
                Some(serde_json::json!({"code":code, "state":state, "size":size}))
            })
            .collect::<Vec<_>>()
    });
    call(
        "dictionaries",
        &serde_json::Value::Array(rows).to_string(),
        "",
    );
    super::render("");
}

fn fetch(code: &str, pack: &Pack, cancel: &AtomicBool) -> Result<(), ()> {
    let root = ROOT.get().ok_or(())?;
    fs::create_dir_all(root).map_err(|_| ())?;
    if !root.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return Err(());
    }
    let url = format!(
        "https://github.com/Sigma711/pp/releases/download/pp-dictionaries-v{}/pp-{code}.bin",
        super::VERSION
    );
    let archive = download::fetch_asset(&url, pack.size, &pack.sha256, |_| {
        !cancel.load(Ordering::Acquire)
    })?;
    if cancel.load(Ordering::Acquire) {
        return Err(());
    }
    fs::rename(archive.path(), root.join(format!("{code}.bin"))).map_err(|_| ())
}

pub(crate) fn handle(action: &str) {
    if action == "dictionary.list" {
        render();
        return;
    }
    let Some((op, key)) = action.split_once(':') else {
        return;
    };
    let Some(code) = canonical(key) else {
        return;
    };
    let Some(pack) = catalog().get(code) else {
        return;
    };
    STATE.with_borrow_mut(|s| {
        if let Some(flag) = s.active.get(code) {
            if op == "dictionary.cancel" {
                flag.store(true, Ordering::Release);
            }
            return;
        }
        match op {
            "dictionary.remove" => {
                if let Some(path) = file(code)
                    && fs::remove_file(path).is_ok()
                {
                    s.failed.remove(code);
                }
            }
            "dictionary.download" if installed(code).is_none() => {
                let flag = Arc::new(AtomicBool::new(false));
                s.active.insert(code, flag.clone());
                s.failed.remove(code);
                std::thread::spawn(move || {
                    let failed = fetch(code, pack, &flag).is_err() && !flag.load(Ordering::Acquire);
                    on_main(move || {
                        STATE.with_borrow_mut(|s| {
                            s.active.remove(code);
                            if failed {
                                s.failed.insert(code);
                            }
                        });
                        render();
                        super::download_finished();
                    });
                });
            }
            _ => {}
        }
    });
    render();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builtins_and_script_variants_share_resources() {
        assert_eq!(codes().count(), 99);
        assert_eq!(codes().filter(|lang| BUNDLED.contains(lang)).count(), 8);
        assert_eq!(canonical("zh-TR"), Some("zh"));
        assert_eq!(canonical("mn-Cyrl"), Some("mn"));
        assert_eq!(canonical("kk-Cyrl"), Some("kk"));
        assert_eq!(canonical("../en"), None);
    }
}

#[cfg(test)]
#[test]
fn only_valid_catalog_entries_can_be_downloaded_and_uninstall_keeps_personal_files() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let path = root.join("catalog.json");
    let manifest = serde_json::json!({
        "de": {"size": 45, "sha256": "a".repeat(64)},
        "en": {"size": 1, "sha256": "b".repeat(64)},
        "../x": {"size": 90, "sha256": "fake"}
    });
    fs::write(&path, manifest.to_string()).unwrap();
    let catalog = load(&path);
    assert_eq!(catalog.keys().collect::<Vec<_>>(), ["de"]);
    let folder = root.join(FOLDER);
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("de.bin"), b"test").unwrap();
    fs::write(folder.join("mine.txt"), b"keep").unwrap();
    cleanup(root);
    assert!(!folder.join("de.bin").exists());
    assert!(folder.join("mine.txt").exists());
}

#[cfg(test)]
#[test]
fn modified_dictionary_is_rejected_even_at_the_same_size() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("de.bin");
    fs::write(&path, b"trusted!").unwrap();
    let pack = Pack {
        size: 8,
        sha256: download::digest(&path).unwrap(),
    };
    assert!(pack.verify(&path));
    fs::write(&path, b"changed!").unwrap();
    assert!(!pack.verify(&path));
}
