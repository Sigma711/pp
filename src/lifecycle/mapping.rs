use super::Result;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::os::unix::{
    fs::{MetadataExt, OpenOptionsExt},
    io::AsRawFd,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const NO_KEYBOARD: &str = "PP could not find a keyboard it can remap individually.";
const UNREADABLE: &str = "PP could not read the existing keyboard mapping. Remapping was stopped.";
const AMBIGUOUS: &str = "PP could not uniquely identify this keyboard. Remapping was stopped.";
const CONFLICT: &str = "The microphone key or F5 is already used in another keyboard mapping.";
const VERIFICATION: &str = "macOS did not confirm the keyboard mapping change.";
const BUSY: &str = "Another PP process is working on the keyboard mapping.";
pub(super) const LOCK_ERROR: &str = "PP could not verify its keyboard mapping lock file.";
const SOURCE: &str = "HIDKeyboardModifierMappingSrc";
const DESTINATION: &str = "HIDKeyboardModifierMappingDst";
const MIC: Pair = Pair {
    source: 0xC_0000_00CF,
    destination: 0x7_0000_003E,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
struct Pair {
    #[serde(rename = "HIDKeyboardModifierMappingSrc")]
    source: u64,
    #[serde(rename = "HIDKeyboardModifierMappingDst")]
    destination: u64,
}

#[derive(PartialEq, Eq, Serialize, Deserialize)]
struct Keyboard {
    #[serde(rename = "type")]
    kind: String,
    #[serde(rename = "IORegistryEntryID")]
    registry_id: u64,
    #[serde(rename = "Product")]
    product: String,
    #[serde(rename = "ProductID")]
    product_id: u64,
    #[serde(rename = "VendorID")]
    vendor_id: u64,
    #[serde(rename = "LocationID")]
    location_id: u64,
    #[serde(rename = "Transport")]
    transport: String,
    #[serde(rename = "PrimaryUsagePage")]
    usage_page: u64,
    #[serde(rename = "PrimaryUsage")]
    usage: u64,
}

impl Keyboard {
    fn matching_argument(&self) -> String {
        json!({
            "Product": self.product, "ProductID": self.product_id, "VendorID": self.vendor_id,
            "LocationID": self.location_id, "Transport": self.transport,
            "PrimaryUsagePage": self.usage_page, "PrimaryUsage": self.usage,
        })
        .to_string()
    }
}

#[derive(Serialize, Deserialize)]
struct Ownership {
    #[serde(rename = "bootSession")]
    boot_session: String,
    keyboards: Vec<Keyboard>,
}

pub(super) trait KeyboardSystem {
    fn command(&self, arguments: &[&str]) -> Result<String>;
    fn boot_session(&self) -> Result<String>;
}

pub(super) struct Mapping<S> {
    directory: PathBuf,
    system: S,
}

impl<S: KeyboardSystem> Mapping<S> {
    pub(super) fn new(directory: PathBuf, system: S) -> Self {
        Self { directory, system }
    }

    fn journal(&self) -> PathBuf {
        self.directory.join("mic-mapping.json")
    }
    fn lock(&self) -> PathBuf {
        self.directory.join("mic-mapping.lock")
    }

    pub(super) fn enabled(&self) -> bool {
        self.journal().symlink_metadata().is_ok()
    }

    pub(super) fn enable(&self) -> Result<()> {
        let _lock = self.acquire_lock()?;
        let boot = self.system.boot_session()?;
        self.restore_locked(&boot)?;

        let keyboards = self.list_keyboards()?;
        if keyboards.is_empty() {
            return Err(NO_KEYBOARD);
        }
        for keyboard in &keyboards {
            Self::check_conflicts(&self.read(keyboard)?.ok_or(AMBIGUOUS)?)?;
        }

        let mut ownership = Ownership {
            boot_session: boot,
            keyboards: Vec::new(),
        };
        let result = self.apply(keyboards, &mut ownership);
        if result.is_err() {
            self.restore_locked(&ownership.boot_session)?;
        }
        result
    }

    fn apply(&self, keyboards: Vec<Keyboard>, ownership: &mut Ownership) -> Result<()> {
        for keyboard in keyboards {
            let mut current = self.read(&keyboard)?.ok_or(AMBIGUOUS)?;
            Self::check_conflicts(&current)?;
            // Persist intent before writing so a terminated process can recover its change.
            ownership.keyboards.push(keyboard);
            self.save(ownership)?;
            current.push(MIC);
            self.replace(ownership.keyboards.last().ok_or(UNREADABLE)?, &current)?;
        }
        Ok(())
    }

    pub(super) fn restore(&self) -> Result<()> {
        if !self.enabled() {
            return Ok(());
        }
        let _lock = self.acquire_lock()?;
        self.restore_locked(&self.system.boot_session()?)
    }

    pub(super) fn restore_for_uninstall(&self) -> Result<()> {
        match self.directory.canonicalize() {
            Ok(path) if path == self.directory => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound && !self.enabled() => {
                return Ok(());
            }
            _ => return Err(LOCK_ERROR),
        }
        match self.lock().symlink_metadata() {
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                if !self.enabled() {
                    return Ok(());
                }
            }
            Err(_) => return Err(LOCK_ERROR),
        }
        let _lock = self.acquire_lock()?;
        if self.enabled() {
            self.restore_locked(&self.system.boot_session()?)?;
        }
        remove_file(&self.lock(), LOCK_ERROR)
    }

    fn restore_locked(&self, boot: &str) -> Result<()> {
        let Some(mut ownership) = self.load()? else {
            return Ok(());
        };
        if ownership.boot_session == boot {
            let connected = self.list_keyboards()?;
            while let Some(keyboard) = ownership.keyboards.last() {
                if connected.contains(keyboard) {
                    let mut current = self.read(keyboard)?.ok_or(AMBIGUOUS)?;
                    match current.iter().filter(|entry| **entry == MIC).count() {
                        0 => {}
                        1 => {
                            current.retain(|entry| *entry != MIC);
                            self.replace(keyboard, &current)?;
                        }
                        _ => return Err(AMBIGUOUS),
                    }
                }
                ownership.keyboards.pop();
                self.save(&ownership)?;
            }
        }
        remove_file(&self.journal(), UNREADABLE)
    }

    fn check_conflicts(mappings: &[Pair]) -> Result<()> {
        if mappings.iter().any(|entry| {
            [entry.source, entry.destination]
                .iter()
                .any(|key| *key == MIC.source || *key == MIC.destination)
        }) {
            return Err(CONFLICT);
        }
        Ok(())
    }

    fn list_keyboards(&self) -> Result<Vec<Keyboard>> {
        let output = self
            .system
            .command(&["list", "--ndjson", "--matching", "keyboard"])?;
        let mut keyboards = Vec::new();
        for line in output.lines().filter(|line| !line.is_empty()) {
            let item: Value = serde_json::from_str(line).map_err(|_| UNREADABLE)?;
            match item.get("type").and_then(Value::as_str) {
                Some("service") => {
                    keyboards.push(serde_json::from_value(item).map_err(|_| UNREADABLE)?)
                }
                Some(_) => {}
                None => return Err(UNREADABLE),
            }
        }
        Ok(keyboards)
    }

    fn read(&self, keyboard: &Keyboard) -> Result<Option<Vec<Pair>>> {
        let output = self.system.command(&[
            "property",
            "--matching",
            &keyboard.matching_argument(),
            "--get",
            "UserKeyMapping",
        ])?;
        let output = output.trim();
        if output.is_empty() {
            return Ok(None);
        }
        let (header, rows) = output.split_once('\n').ok_or(UNREADABLE)?;
        if !header.split_whitespace().eq(["RegistryID", "Key", "Value"]) {
            return Err(UNREADABLE);
        }
        if rows
            .lines()
            .filter(|line| line.split_whitespace().nth(1) == Some("UserKeyMapping"))
            .count()
            != 1
        {
            return Err(AMBIGUOUS);
        }
        let (registry_id, rest) = rows
            .trim_start()
            .split_once(char::is_whitespace)
            .ok_or(UNREADABLE)?;
        let (key, property) = rest
            .trim_start()
            .split_once(char::is_whitespace)
            .ok_or(UNREADABLE)?;
        if key != "UserKeyMapping" {
            return Err(UNREADABLE);
        }
        if u64::from_str_radix(registry_id, 16).ok() != Some(keyboard.registry_id) {
            return Err(AMBIGUOUS);
        }
        parse_mappings(property.trim()).map(Some)
    }

    fn replace(&self, keyboard: &Keyboard, mappings: &[Pair]) -> Result<()> {
        let property = json!({ "UserKeyMapping": mappings }).to_string();
        self.system.command(&[
            "property",
            "--matching",
            &keyboard.matching_argument(),
            "--set",
            &property,
        ])?;
        if self.read(keyboard)?.as_deref() != Some(mappings) {
            return Err(VERIFICATION);
        }
        Ok(())
    }

    fn load(&self) -> Result<Option<Ownership>> {
        let mut file = match OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(self.journal())
        {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(UNREADABLE),
        };
        if !file.metadata().map_err(|_| UNREADABLE)?.is_file() {
            return Err(UNREADABLE);
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(|_| UNREADABLE)?;
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|_| UNREADABLE)
    }

    fn save(&self, ownership: &Ownership) -> Result<()> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let (tmp, mut file) = loop {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let tmp = self
                .directory
                .join(format!(".mic-mapping.{}.{id}.tmp", std::process::id()));
            match OpenOptions::new()
                .create_new(true)
                .write(true)
                .mode(0o600)
                .open(&tmp)
            {
                Ok(file) => break (tmp, file),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(_) => return Err(UNREADABLE),
            }
        };
        let updated = (|| {
            serde_json::to_writer(&mut file, ownership).map_err(|_| UNREADABLE)?;
            file.sync_data().map_err(|_| UNREADABLE)?;
            fs::rename(&tmp, self.journal()).map_err(|_| UNREADABLE)
        })();
        if updated.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        updated
    }

    fn acquire_lock(&self) -> Result<MappingLock> {
        fs::create_dir_all(&self.directory).map_err(|_| LOCK_ERROR)?;
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(self.lock())
            .map_err(|_| LOCK_ERROR)?;
        // The open File owns this descriptor for the duration of the operation.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return Err(BUSY);
        }
        let metadata = file.metadata().map_err(|_| LOCK_ERROR)?;
        if !metadata.is_file() || metadata.nlink() == 0 {
            return Err(LOCK_ERROR);
        }
        Ok(MappingLock(file))
    }
}

struct MappingLock(File);

impl Drop for MappingLock {
    fn drop(&mut self) {
        // Closing one descriptor does not release flock while a concurrent spawn
        // still holds a duplicate of the same open file description.
        let _ = self.0.unlock();
    }
}

#[test]
fn release_lock_even_if_a_descriptor_was_duplicated() {
    let path = std::env::temp_dir().join(format!("pp-lock-{}", std::process::id()));
    let file = File::create_new(&path).unwrap();
    let competing = File::open(&path).unwrap();
    fs::remove_file(path).unwrap();
    file.try_lock().unwrap();
    let duplicate = file.try_clone().unwrap();
    let guard = MappingLock(file);
    assert!(competing.try_lock().is_err());
    drop(guard);
    competing.try_lock().unwrap();
    drop(duplicate);
}

fn remove_file(path: &Path, error: &'static str) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(reason) if reason.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(error),
    }
}

fn parse_number(raw: &str) -> Option<u64> {
    let raw = raw.trim();
    let raw = raw
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .unwrap_or(raw);
    match raw.strip_prefix("0x").or_else(|| raw.strip_prefix("0X")) {
        Some(hex) => u64::from_str_radix(hex, 16).ok(),
        None => raw.parse().ok(),
    }
}

fn parse_mappings(property: &str) -> Result<Vec<Pair>> {
    if property == "(null)" {
        return Ok(Vec::new());
    }
    let mut list = property
        .strip_prefix('(')
        .and_then(|value| value.strip_suffix(')'))
        .ok_or(UNREADABLE)?
        .trim();
    let mut mappings = Vec::new();
    // hidutil prints an OpenStep array. Accept only its complete mapping dictionaries.
    while !list.is_empty() {
        let (record, rest) = list
            .strip_prefix('{')
            .and_then(|value| value.split_once('}'))
            .ok_or(UNREADABLE)?;
        let mut source = None;
        let mut destination = None;
        for field in record
            .trim()
            .strip_suffix(';')
            .ok_or(UNREADABLE)?
            .split(';')
        {
            let (key, value) = field.split_once('=').ok_or(UNREADABLE)?;
            let number = parse_number(value).ok_or(UNREADABLE)?;
            match key.trim() {
                SOURCE if source.is_none() => source = Some(number),
                DESTINATION if destination.is_none() => destination = Some(number),
                _ => return Err(UNREADABLE),
            }
        }
        mappings.push(Pair {
            source: source.ok_or(UNREADABLE)?,
            destination: destination.ok_or(UNREADABLE)?,
        });
        list = rest.trim();
        if !list.is_empty() {
            list = list.strip_prefix(',').ok_or(UNREADABLE)?.trim_start();
        }
    }
    Ok(mappings)
}

#[cfg(target_os = "macos")]
pub(super) struct MacKeyboard;

#[cfg(target_os = "macos")]
impl KeyboardSystem for MacKeyboard {
    fn command(&self, arguments: &[&str]) -> Result<String> {
        let output = std::process::Command::new("/usr/bin/hidutil")
            .args(arguments)
            .output()
            .map_err(|_| "PP could not run hidutil.")?;
        if !output.status.success() {
            return Err("PP could not run hidutil.");
        }
        String::from_utf8(output.stdout).map_err(|_| UNREADABLE)
    }

    fn boot_session(&self) -> Result<String> {
        const BOOT_ERROR: &str = "PP could not verify the current macOS boot session.";
        let mut bytes = [0_u8; 64];
        let mut size = bytes.len();
        // sysctlbyname writes no more than the advertised buffer capacity.
        let status = unsafe {
            libc::sysctlbyname(
                c"kern.bootsessionuuid".as_ptr(),
                bytes.as_mut_ptr().cast(),
                &mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        if status != 0 || !(2..=bytes.len()).contains(&size) {
            return Err(BOOT_ERROR);
        }
        let value = std::ffi::CStr::from_bytes_with_nul(&bytes[..size]).map_err(|_| BOOT_ERROR)?;
        value.to_str().map(str::to_owned).map_err(|_| BOOT_ERROR)
    }
}
