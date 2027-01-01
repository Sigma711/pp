use super::mapping::{KeyboardSystem, Mapping};
use super::*;
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::fs;
use std::os::fd::AsRawFd;
use std::sync::atomic::{AtomicU64, Ordering};

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let base = std::env::temp_dir().canonicalize().unwrap();
        loop {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = base.join(format!("pp-lifecycle-{}-{id}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("Could not create temporary directory: {error}"),
            }
        }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct LoginFixture {
    app: PathBuf,
    id: &'static str,
    status: Cell<LoginStatus>,
    change_takes_effect: Cell<bool>,
    trash_succeeds: Cell<bool>,
    events: RefCell<Vec<&'static str>>,
}

impl LoginFixture {
    fn new(root: &Path) -> Self {
        let app = root.join("PP.app");
        fs::create_dir(&app).unwrap();
        Self {
            app,
            id: BUNDLE_ID,
            status: Cell::new(LoginStatus::Off),
            change_takes_effect: Cell::new(true),
            trash_succeeds: Cell::new(true),
            events: RefCell::new(Vec::new()),
        }
    }
}

impl System for LoginFixture {
    fn login_status(&self) -> LoginStatus {
        self.status.get()
    }

    fn change_login(&self, enabled: bool) -> bool {
        self.events
            .borrow_mut()
            .push(if enabled { "register" } else { "unregister" });
        if !self.change_takes_effect.get() {
            return false;
        }
        self.status.set(if enabled {
            LoginStatus::Approval
        } else {
            LoginStatus::Off
        });
        true
    }

    fn bundle(&self) -> Result<BundleInfo> {
        Ok(BundleInfo {
            path: self.app.clone(),
            id: self.id.into(),
            package_type: "APPL".into(),
        })
    }

    fn trash(&self, app: &Path) -> Result<()> {
        assert_eq!(app, self.app);
        self.events.borrow_mut().push("trash");
        self.trash_succeeds.get().then_some(()).ok_or(TRASH_ERROR)
    }

    fn clear_preferences(&self, domain: &str) {
        assert_eq!(domain, BUNDLE_ID);
        self.events.borrow_mut().push("clear");
    }
}

#[test]
fn login_requests_use_readback_and_do_not_repeat() {
    let temp = TempDir::new();
    let system = LoginFixture::new(&temp.0);
    assert_eq!(update_login(&system, false), Ok(()));
    assert_eq!(update_login(&system, true), Ok(()));
    assert!(system.status.get() == LoginStatus::Approval);
    assert_eq!(update_login(&system, true), Ok(()));
    system.status.set(LoginStatus::Enabled);
    assert_eq!(update_login(&system, false), Ok(()));
    system.change_takes_effect.set(false);
    system.status.set(LoginStatus::Unknown);
    assert_eq!(update_login(&system, true), Err(LOGIN_ERROR));
    assert_eq!(
        *system.events.borrow(),
        ["register", "unregister", "register"]
    );
}

#[test]
fn uninstall_verifies_identity_and_cleans_only_after_trash() {
    let temp = TempDir::new();
    let mut system = LoginFixture::new(&temp.0);
    system.status.set(LoginStatus::Enabled);
    system.id = "test.other.app";
    assert_eq!(
        uninstall_app(&system, &temp.0, || panic!("unexpected restore")),
        Err(BUNDLE_ERROR)
    );
    assert!(system.events.borrow().is_empty());

    system.id = BUNDLE_ID;
    system.change_takes_effect.set(false);
    assert_eq!(
        uninstall_app(&system, &temp.0, || panic!("unexpected restore")),
        Err(LOGIN_ERROR)
    );
    system.change_takes_effect.set(true);
    assert_eq!(
        uninstall_app(&system, &temp.0, || Err("restore failed")),
        Err("restore failed")
    );
    assert_eq!(*system.events.borrow(), ["unregister", "unregister"]);

    let models = temp.0.join("pp-model-v1");
    fs::create_dir(&models).unwrap();
    fs::write(models.join("model.gguf"), b"test").unwrap();
    let other = temp.0.join("unrelated");
    fs::write(&other, b"keep").unwrap();
    system.trash_succeeds.set(false);
    let restore = || {
        system.events.borrow_mut().push("restore");
        Ok(())
    };
    assert_eq!(uninstall_app(&system, &temp.0, restore), Err(TRASH_ERROR));
    assert_eq!(
        *system.events.borrow(),
        ["unregister", "unregister", "restore", "trash"]
    );
    assert!(models.exists());
    system.trash_succeeds.set(true);
    assert_eq!(uninstall_app(&system, &temp.0, restore), Ok(()));
    assert!(!models.exists());
    assert!(other.exists());
    assert_eq!(
        *system.events.borrow(),
        [
            "unregister",
            "unregister",
            "restore",
            "trash",
            "restore",
            "trash",
            "clear"
        ]
    );
}

const USER_MAPPING: (u64, u64) = (0x7_0000_0039, 0x7_0000_00E0);
const MIC_MAPPING: (u64, u64) = (0xC_0000_00CF, 0x7_0000_003E);

struct KeyboardFixture {
    mappings: RefCell<Vec<(u64, u64)>>,
    readable: Cell<bool>,
    write_takes_effect: Cell<bool>,
    boot: Cell<&'static str>,
    writes: Cell<usize>,
}

impl KeyboardFixture {
    fn new() -> Self {
        Self {
            mappings: RefCell::new(vec![USER_MAPPING]),
            readable: Cell::new(true),
            write_takes_effect: Cell::new(true),
            boot: Cell::new("boot-one"),
            writes: Cell::new(0),
        }
    }
}

impl KeyboardSystem for &KeyboardFixture {
    fn command(&self, arguments: &[&str]) -> Result<String> {
        match arguments {
            ["list", "--ndjson", "--matching", "keyboard"] => Ok(r#"{"type":"service","IORegistryEntryID":42,"Product":"Fixture Keyboard","ProductID":1,"VendorID":2,"LocationID":3,"Transport":"USB","PrimaryUsagePage":1,"PrimaryUsage":6}"#.into()),
            ["property", "--matching", _, "--get", "UserKeyMapping"] => {
                if !self.readable.get() { return Ok(String::new()); }
                let body = self.mappings.borrow().iter().map(|(source, destination)| {
                    format!("{{ HIDKeyboardModifierMappingSrc = {source}; HIDKeyboardModifierMappingDst = 0x{destination:X}; }}")
                }).collect::<Vec<_>>().join(",\n");
                Ok(format!("RegistryID   Key    Value\n2a    UserKeyMapping (\n{body}\n)"))
            }
            ["property", "--matching", _, "--set", property] => {
                self.writes.set(self.writes.get() + 1);
                let json: Value = serde_json::from_str(property).unwrap();
                if self.write_takes_effect.get() {
                    *self.mappings.borrow_mut() = json["UserKeyMapping"].as_array().unwrap().iter().map(|entry| (
                        entry["HIDKeyboardModifierMappingSrc"].as_u64().unwrap(),
                        entry["HIDKeyboardModifierMappingDst"].as_u64().unwrap(),
                    )).collect();
                }
                Ok(String::new())
            }
            _ => panic!("Unexpected command: {arguments:?}"),
        }
    }

    fn boot_session(&self) -> Result<String> {
        Ok(self.boot.get().into())
    }
}

#[test]
fn mapping_restore_preserves_keys_it_does_not_own() {
    let temp = TempDir::new();
    let keyboard = KeyboardFixture::new();
    let mapping = Mapping::new(temp.0.clone(), &keyboard);
    mapping.enable().unwrap();
    assert!(mapping.enabled());
    assert_eq!(*keyboard.mappings.borrow(), [USER_MAPPING, MIC_MAPPING]);
    keyboard.mappings.borrow_mut().push((3, 4));
    mapping.restore().unwrap();
    assert!(!mapping.enabled());
    assert_eq!(*keyboard.mappings.borrow(), [USER_MAPPING, (3, 4)]);

    keyboard.mappings.borrow_mut().push(MIC_MAPPING);
    let writes = keyboard.writes.get();
    assert!(mapping.enable().is_err());
    assert_eq!(keyboard.writes.get(), writes);
    assert!(!mapping.enabled());
}

#[test]
fn remap_verifies_writes_and_old_journal_does_not_touch_new_boot() {
    let temp = TempDir::new();
    let keyboard = KeyboardFixture::new();
    let mapping = Mapping::new(temp.0.clone(), &keyboard);
    keyboard.write_takes_effect.set(false);
    assert!(mapping.enable().is_err());
    assert!(!mapping.enabled());
    assert_eq!(*keyboard.mappings.borrow(), [USER_MAPPING]);

    keyboard.write_takes_effect.set(true);
    mapping.enable().unwrap();
    keyboard.boot.set("boot-two");
    keyboard.readable.set(false);
    let writes = keyboard.writes.get();
    mapping.restore().unwrap();
    assert!(!mapping.enabled());
    assert_eq!(keyboard.writes.get(), writes);
}

#[test]
fn restore_accepts_the_previous_swift_journal_format() {
    let temp = TempDir::new();
    let keyboard = KeyboardFixture::new();
    keyboard.mappings.borrow_mut().push(MIC_MAPPING);
    let mapping = Mapping::new(temp.0.clone(), &keyboard);
    fs::write(
        temp.0.join("mic-mapping.json"),
        r#"{
        "bootSession": "boot-one", "keyboards": [{
            "type": "service", "IORegistryEntryID": 42, "Product": "Fixture Keyboard",
            "ProductID": 1, "VendorID": 2, "LocationID": 3, "Transport": "USB",
            "PrimaryUsagePage": 1, "PrimaryUsage": 6
        }]
    }"#,
    )
    .unwrap();
    mapping.restore().unwrap();
    assert!(!mapping.enabled());
    assert_eq!(*keyboard.mappings.borrow(), [USER_MAPPING]);
}

#[test]
fn uninstall_retains_the_journal_when_readback_is_missing_or_lock_is_held() {
    let temp = TempDir::new();
    let keyboard = KeyboardFixture::new();
    let mapping = Mapping::new(temp.0.clone(), &keyboard);
    mapping.enable().unwrap();
    keyboard.readable.set(false);
    assert!(mapping.restore_for_uninstall().is_err());
    assert!(mapping.enabled());
    keyboard.readable.set(true);

    let lock = temp.0.join("mic-mapping.lock");
    let file = fs::File::open(&lock).unwrap();
    assert_eq!(
        unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
        0
    );
    assert!(mapping.restore_for_uninstall().is_err());
    assert!(mapping.enabled());
    file.unlock().unwrap();
    drop(file);

    let unrelated = temp.0.join("keep");
    fs::write(&unrelated, b"keep").unwrap();
    mapping.restore_for_uninstall().unwrap();
    assert_eq!(fs::read(unrelated).unwrap(), b"keep");
    assert!(!mapping.enabled());
    assert!(!lock.exists());
}
