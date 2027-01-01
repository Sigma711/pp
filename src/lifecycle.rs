mod mapping;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

const BUNDLE_ID: &str = "local.lilt.mac";
const LOGIN_ERROR: &str = "macOS did not confirm the change. Check Login Items in System Settings.";
const BUNDLE_ERROR: &str = "PP could not verify the running app bundle. Uninstall was stopped.";
const TRASH_ERROR: &str = "PP could not move the application to the Trash.";

type Result<T> = std::result::Result<T, &'static str>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum LoginStatus {
    Off,
    Enabled,
    Approval,
    Unknown,
}

struct BundleInfo {
    path: PathBuf,
    id: String,
    package_type: String,
}

trait System {
    fn login_status(&self) -> LoginStatus;
    fn change_login(&self, enabled: bool) -> bool;
    fn bundle(&self) -> Result<BundleInfo>;
    fn trash(&self, app: &Path) -> Result<()>;
    fn clear_preferences(&self, domain: &str);
}

fn update_login(system: &impl System, enabled: bool) -> Result<()> {
    let reached = || match system.login_status() {
        LoginStatus::Off => !enabled,
        LoginStatus::Enabled | LoginStatus::Approval => enabled,
        LoginStatus::Unknown => false,
    };
    if !reached() {
        system.change_login(enabled);
        // Re-read even on error because System Settings may have changed the item concurrently.
        if !reached() {
            return Err(LOGIN_ERROR);
        }
    }
    Ok(())
}

fn uninstall_app(
    system: &impl System,
    support: &Path,
    restore_mapping: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let bundle = system.bundle()?;
    let app = &bundle.path;
    let has_app_extension = app
        .extension()
        .is_some_and(|value| value.eq_ignore_ascii_case("app"));
    if bundle.id != BUNDLE_ID
        || bundle.package_type != "APPL"
        || !has_app_extension
        || app.canonicalize().as_ref().ok() != Some(app)
    {
        return Err(BUNDLE_ERROR);
    }

    update_login(system, false)?;
    restore_mapping()?;
    system.trash(app)?;
    system.clear_preferences(BUNDLE_ID);
    crate::update::model::cleanup(support);
    crate::update::dictionaries::cleanup(support);
    Ok(())
}

#[cfg(target_os = "macos")]
mod native {
    use super::*;
    use std::ffi::{CString, c_char};

    unsafe extern "C" {
        fn pp_system_login_status() -> i32;
        fn pp_system_set_login(enabled: bool) -> bool;
        fn pp_system_string(field: i32, buffer: *mut u8, capacity: usize) -> usize;
        fn pp_system_trash(path: *const c_char) -> bool;
        fn pp_system_clear_preferences(domain: *const c_char);
        fn pp_system_open_login_settings();
    }

    struct Mac;

    fn read_string(field: i32) -> Option<String> {
        // The first call measures UTF-8; the second writes at most the supplied capacity.
        let size = unsafe { pp_system_string(field, std::ptr::null_mut(), 0) };
        let mut bytes = vec![0; size];
        let written = unsafe { pp_system_string(field, bytes.as_mut_ptr(), size) };
        (written == size)
            .then(|| String::from_utf8(bytes).ok())
            .flatten()
    }

    impl System for Mac {
        fn login_status(&self) -> LoginStatus {
            match unsafe { pp_system_login_status() } {
                0 => LoginStatus::Off,
                1 => LoginStatus::Enabled,
                2 => LoginStatus::Approval,
                _ => LoginStatus::Unknown,
            }
        }

        fn change_login(&self, enabled: bool) -> bool {
            unsafe { pp_system_set_login(enabled) }
        }

        fn bundle(&self) -> Result<BundleInfo> {
            Ok(BundleInfo {
                path: crate::installed::current_app().ok_or(BUNDLE_ERROR)?,
                id: read_string(2).ok_or(BUNDLE_ERROR)?,
                package_type: read_string(3).ok_or(BUNDLE_ERROR)?,
            })
        }

        fn trash(&self, app: &Path) -> Result<()> {
            let path = CString::new(app.as_os_str().as_encoded_bytes()).map_err(|_| TRASH_ERROR)?;
            unsafe { pp_system_trash(path.as_ptr()) }
                .then_some(())
                .ok_or(TRASH_ERROR)
        }

        fn clear_preferences(&self, domain: &str) {
            if let Ok(domain) = CString::new(domain) {
                unsafe { pp_system_clear_preferences(domain.as_ptr()) };
            }
        }
    }

    fn mapping_directory() -> Result<PathBuf> {
        // Keep the original location to recover any outstanding mapping journal.
        read_string(0)
            .filter(|value| !value.is_empty())
            .map(|value| PathBuf::from(value).join("Lilt"))
            .ok_or(mapping::LOCK_ERROR)
    }

    pub fn support_directory() -> Option<PathBuf> {
        mapping_directory().ok()
    }

    pub fn login_status() -> i32 {
        match Mac.login_status() {
            LoginStatus::Enabled => 1,
            LoginStatus::Approval => 2,
            LoginStatus::Off | LoginStatus::Unknown => 0,
        }
    }

    pub fn set_login(enabled: bool) -> std::result::Result<(), String> {
        update_login(&Mac, enabled).map_err(String::from)
    }

    pub fn mapping_enabled() -> bool {
        mapping_directory()
            .is_ok_and(|path| mapping::Mapping::new(path, mapping::MacKeyboard).enabled())
    }

    pub fn set_mapping(enabled: bool) -> std::result::Result<(), String> {
        let mapping = mapping::Mapping::new(mapping_directory()?, mapping::MacKeyboard);
        if enabled {
            mapping.enable()
        } else {
            mapping.restore()
        }
        .map_err(String::from)
    }

    pub fn uninstall() -> std::result::Result<(), String> {
        let support = mapping_directory()?;
        uninstall_app(&Mac, &support, || {
            mapping::Mapping::new(support.clone(), mapping::MacKeyboard).restore_for_uninstall()
        })
        .map_err(String::from)
    }

    pub fn open_login_settings() {
        unsafe { pp_system_open_login_settings() };
    }
}

#[cfg(target_os = "macos")]
pub use native::*;
