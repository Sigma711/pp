//! Signed, data-only updates. The app and its bundled fallback stay immutable.
use super::{Stamp, download};
use serde::Deserialize;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
    sync::{Mutex, OnceLock},
};

const PUBLIC_KEY: &[u8] = include_bytes!("../../assets/resource-public.pem");
const CHANNEL: &str = "https://github.com/Sigma711/pp/releases/download/pp-data-v1";
const MAX_MANIFEST: usize = 8192;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    payload: String,
    signature: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Offer {
    kind: String,
    pub revision: u32,
    pub size: u64,
    sha256: String,
    #[serde(skip)]
    manifest: Vec<u8>,
}

impl Offer {
    fn parse(bytes: &[u8], key: &[u8]) -> Result<Self, ()> {
        if bytes.len() > MAX_MANIFEST {
            return Err(());
        }
        let Envelope { payload, signature } = serde_json::from_slice(bytes).map_err(|_| ())?;
        if !signature.is_ascii() || !signature.len().is_multiple_of(2) {
            return Err(());
        }
        let signature = (0..signature.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&signature[i..i + 2], 16).map_err(|_| ()))
            .collect::<Result<Vec<_>, _>>()?;
        let scratch = tempfile::tempdir().map_err(|_| ())?;
        for (name, data) in [
            ("key", key),
            ("sig", &signature),
            ("body", payload.as_bytes()),
        ] {
            fs::write(scratch.path().join(name), data).map_err(|_| ())?;
        }
        let verified = Command::new("/usr/bin/openssl")
            .current_dir(scratch.path())
            .env_clear()
            .args([
                "dgst",
                "-sha256",
                "-verify",
                "key",
                "-signature",
                "sig",
                "body",
            ])
            .output()
            .map_err(|_| ())?;
        if !verified.status.success() {
            return Err(());
        }
        let mut offer: Self = serde_json::from_str(&payload).map_err(|_| ())?;
        if offer.kind != "model"
            || !(1..=i32::MAX as u32).contains(&offer.revision)
            || !(1_048_576..=2_000_000_000).contains(&offer.size)
            || offer.sha256.len() != 64
            || !offer
                .sha256
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        {
            return Err(());
        }
        offer.manifest = bytes.to_vec();
        Ok(offer)
    }
}

#[cfg(test)]
pub(super) fn sample_offer() -> Offer {
    Offer {
        kind: "model".into(),
        revision: 1,
        size: 1 << 20,
        sha256: "0".repeat(64),
        manifest: vec![],
    }
}

const ACTIVE: &str = "pp-model-v1";
const MODEL: &str = "model.gguf";
const MANIFEST: &str = "model.json";

fn local_offer(directory: &Path, key: &[u8]) -> Option<Offer> {
    if !directory.symlink_metadata().ok()?.is_dir() {
        return None;
    }
    let file = directory.join(MANIFEST);
    let meta = file.symlink_metadata().ok()?;
    if !meta.is_file() || meta.len() > MAX_MANIFEST as u64 {
        return None;
    }
    Offer::parse(&fs::read(file).ok()?, key).ok()
}

fn installed(support: &Path, key: &[u8]) -> Option<Offer> {
    let dir = support.join(ACTIVE);
    let offer = local_offer(&dir, key)?;
    let path = dir.join(MODEL);
    let meta = path.symlink_metadata().ok()?;
    (meta.is_file() && meta.len() == offer.size && download::digest(&path)? == offer.sha256)
        .then_some(offer)
}

fn activate(
    support: &Path,
    offer: &Offer,
    data: download::Archive,
    key: &[u8],
    probe: impl FnOnce(&Path) -> bool,
) -> Result<(), ()> {
    let current = support.join(ACTIVE);
    if local_offer(&current, key).is_some_and(|old| {
        old.revision > offer.revision
            || (old.revision == offer.revision
                && (old.sha256 != offer.sha256 || installed(support, key).is_some()))
    }) {
        return Err(());
    }
    let stage = tempfile::Builder::new()
        .prefix(".pp-model-")
        .tempdir_in(support)
        .map_err(|_| ())?;
    let candidate = stage.path().join(MODEL);
    fs::rename(data.path(), &candidate).map_err(|_| ())?;
    let mut header = [0; 8];
    fs::File::open(&candidate)
        .and_then(|mut f| f.read_exact(&mut header))
        .map_err(|_| ())?;
    if header != *b"GGUF\x03\0\0\0" {
        return Err(());
    }
    fs::write(stage.path().join(MANIFEST), &offer.manifest).map_err(|_| ())?;
    if !probe(&candidate) {
        return Err(());
    }
    if !current.try_exists().map_err(|_| ())? {
        return fs::rename(stage.path(), current).map_err(|_| ());
    }
    if !current.symlink_metadata().map_err(|_| ())?.is_dir() {
        return Err(());
    }
    for entry in fs::read_dir(&current).map_err(|_| ())? {
        let entry = entry.map_err(|_| ())?;
        if !matches!(entry.file_name().to_str(), Some(MODEL | MANIFEST))
            || !entry.file_type().map_err(|_| ())?.is_file()
        {
            return Err(());
        }
    }
    // Exchange the model and its signed metadata together. Remove only known files after the swap.
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let name = |p: &Path| CString::new(p.as_os_str().as_bytes()).map_err(|_| ());
    let from = name(stage.path())?;
    let to = name(&current)?;
    // SAFETY: both NUL-terminated paths live through the call on the same volume.
    if unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_SWAP) } != 0 {
        return Err(());
    }
    remove_pair(&stage.keep());
    Ok(())
}

struct Store {
    support: PathBuf,
    verified_files: Mutex<Option<(Stamp, Stamp)>>,
}

impl Store {
    fn new(support: PathBuf) -> Self {
        Self {
            support,
            verified_files: Mutex::new(None),
        }
    }

    // Hash once per unchanged file pair, never once per translated chunk.
    fn verified(&self, key: &[u8]) -> Option<PathBuf> {
        let dir = self.support.join(ACTIVE);
        if !dir.symlink_metadata().ok()?.is_dir() {
            return None;
        }
        let model = dir.join(MODEL);
        let stamp = || Some((Stamp::read(&model)?, Stamp::read(&dir.join(MANIFEST))?));
        let before = stamp()?;
        let mut cache = self.verified_files.lock().ok()?;
        if cache.as_ref() != Some(&before) {
            installed(&self.support, key)?;
            if before != stamp()? {
                return None;
            }
            *cache = Some(before);
        }
        Some(model)
    }
}

static STORE: OnceLock<Store> = OnceLock::new();

pub(crate) fn initialize(support: PathBuf) {
    clean_staging(&support);
    let _ = STORE.set(Store::new(support));
}

pub(crate) fn active() -> Option<PathBuf> {
    STORE.get()?.verified(PUBLIC_KEY)
}

pub(super) fn check() -> Result<Option<Offer>, ()> {
    let store = STORE.get().ok_or(())?;
    let response = download::curl()
        .args([
            "--location",
            "--max-redirs",
            "3",
            "--max-time",
            "15",
            "--max-filesize",
            &MAX_MANIFEST.to_string(),
            "--write-out",
            "\n%{http_code}",
            "--",
            &format!("{CHANNEL}/{MANIFEST}"),
        ])
        .output()
        .map_err(|_| ())?;
    if !response.status.success() {
        return Err(());
    }
    let (body, status) = response.stdout.split_last_chunk::<4>().ok_or(())?;
    match status {
        b"\n404" => Ok(None),
        b"\n200" => {
            let offer = Offer::parse(body, PUBLIC_KEY)?;
            let local = local_offer(&store.support.join(ACTIVE), PUBLIC_KEY);
            if local.is_some_and(|old| {
                old.revision > offer.revision
                    || (old.revision == offer.revision && store.verified(PUBLIC_KEY).is_some())
            }) {
                return Ok(None);
            }
            Ok(Some(offer))
        }
        _ => Err(()),
    }
}

pub(super) fn install(offer: Offer, mut progress: impl FnMut(u8) -> bool) -> Result<(), ()> {
    let store = STORE.get().ok_or(())?;
    let url = format!("{CHANNEL}/model-{}.gguf", offer.revision);
    let data = download::fetch_asset(&url, offer.size, &offer.sha256, &mut progress)?;
    crate::translate::with_engine_lock(|| {
        activate(&store.support, &offer, data, PUBLIC_KEY, |path| {
            progress(100)
                && crate::translate::probe(&crate::engine(), path, || !progress(100))
                && progress(100)
        })
    })
}

fn remove_pair(directory: &Path) {
    if !directory.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return;
    }
    for name in [MANIFEST, MODEL] {
        let _ = fs::remove_file(directory.join(name));
    }
    let _ = fs::remove_dir(directory);
}

fn clean_staging(support: &Path) {
    if let Ok(entries) = fs::read_dir(support) {
        for entry in entries.flatten() {
            if entry
                .file_name()
                .to_str()
                .is_some_and(|name| name.starts_with(".pp-model-"))
            {
                remove_pair(&entry.path());
            }
        }
    }
}

pub(crate) fn cleanup(support: &Path) {
    clean_staging(support);
    remove_pair(&support.join(ACTIVE));
}

#[cfg(test)]
mod tests;
