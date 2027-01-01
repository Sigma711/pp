use std::ffi::{CStr, CString, OsStr, OsString};
use std::fs::{self, DirBuilder, File, Metadata, OpenOptions};
use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Component, Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

const APP: &str = "PP.app";
const BUNDLE_ID: &str = "local.lilt.mac";
const EXECUTABLE: &str = "Contents/MacOS/PP";
const INFO: &str = "Contents/Info.plist";
const QUARANTINE: &CStr = c"com.apple.quarantine";
const EXTRACTION_PROFILE: &str = r#"(version 1)
(allow default)
(deny file-write*)
(allow file-write* (subpath (param "PP_DESTINATION")))"#;

// The kernel closes this pipe when PP exits, after its termination handlers run.
static RESTART_GATE: Mutex<Option<ChildStdin>> = Mutex::new(None);

#[derive(Debug, PartialEq, Eq)]
pub(super) enum InstallError {
    Location,
    Staging,
    Verification,
    Replacement,
}

impl InstallError {
    pub(super) fn message(&self) -> &'static str {
        match self {
            Self::Location => {
                "PP could not locate the installed app. Open PP from Applications and try again."
            }
            Self::Staging => {
                "PP cannot create update files in the installation folder. Check write access and free space, then try again."
            }
            Self::Verification => "Update verification failed. Download the update again.",
            Self::Replacement => "PP could not replace the installed app. Reopen PP and try again.",
        }
    }
}

pub(super) fn target() -> Result<PathBuf, InstallError> {
    target_for(&std::env::current_exe().map_err(|_| InstallError::Location)?)
}

fn target_for(executable: &Path) -> Result<PathBuf, InstallError> {
    let app = crate::installed::app_for_executable(executable).ok_or(InstallError::Location)?;
    check_destination(&app)?;
    Ok(app)
}

fn check_destination(app: &Path) -> Result<(), InstallError> {
    let parent = app.parent().ok_or(InstallError::Location)?;
    let path = c_path(parent).map_err(|_| InstallError::Location)?;
    // Check without creating files during automatic downloads. Staging is authoritative.
    if unsafe { libc::access(path.as_ptr(), libc::W_OK | libc::X_OK) } != 0 {
        return Err(InstallError::Staging);
    }
    Ok(())
}

pub(super) fn install(
    archive: &Path,
    version: &str,
    reuse_model: bool,
) -> Result<(), InstallError> {
    let mut gate = RESTART_GATE.lock().map_err(|_| InstallError::Replacement)?;
    if gate.is_some() {
        return Err(InstallError::Replacement);
    }
    let current = target()?;
    let replacement = Replacement::prepare(&current, archive, version, reuse_model)?;
    let restart = Restart::open_app(&current).map_err(|_| InstallError::Replacement)?;
    *gate = Some(
        replacement
            .commit(restart)
            .map_err(|_| InstallError::Replacement)?,
    );
    Ok(())
}

struct Replacement<'a> {
    current: &'a Path,
    original: Metadata,
    stage: Staging,
    payload: PathBuf,
}

impl<'a> Replacement<'a> {
    fn prepare(
        current: &'a Path,
        archive: &Path,
        version: &str,
        reuse_model: bool,
    ) -> Result<Self, InstallError> {
        if !current.is_absolute()
            || current.extension() != Some(OsStr::new("app"))
            || current.canonicalize().ok().as_deref() != Some(current)
        {
            return Err(InstallError::Location);
        }
        let original = fs::symlink_metadata(current).map_err(|_| InstallError::Location)?;
        if !original.is_dir() {
            return Err(InstallError::Location);
        }
        if version.is_empty()
            || version.starts_with('v')
            || !archive.is_absolute()
            || !fs::symlink_metadata(archive).is_ok_and(|entry| entry.is_file())
        {
            return Err(InstallError::Verification);
        }
        let stage = Staging::create(current.parent().ok_or(InstallError::Location)?)
            .map_err(|_| InstallError::Staging)?;
        let payload = stage.path.join("payload");
        DirBuilder::new()
            .mode(0o700)
            .create(&payload)
            .map_err(|_| InstallError::Staging)?;
        extract(archive, &payload).map_err(|_| InstallError::Verification)?;
        let replacement = Self {
            current,
            original,
            stage,
            payload,
        };
        replacement
            .verify(archive, version, reuse_model)
            .map_err(|_| InstallError::Verification)?;
        Ok(replacement)
    }

    fn verify(&self, archive: &Path, version: &str, reuse_model: bool) -> Result<(), ()> {
        let current = self.current;
        let payload = &self.payload;
        let staged_app = payload.join(APP);
        let entries = fs::read_dir(payload).map_err(|_| ())?;
        for entry in entries {
            if entry.map_err(|_| ())?.file_name() != APP {
                return Err(());
            }
        }
        check_tree(&staged_app)?;
        if reuse_model {
            restore_model(current, &staged_app)?;
        }
        check_bundle(&staged_app, version)?;
        preserve_quarantine(&staged_app, archive, current)?;
        let mut verify = Command::new("/usr/bin/codesign");
        verify.env_clear().args(["--verify", "--deep", "--strict"]);
        if let Some(requirement) = signature_requirement(
            option_env!("PP_APPLE_TEAM_ID"),
            option_env!("PP_SELF_SIGNED_SHA1"),
        )? {
            verify.arg("--test-requirement").arg(requirement);
        }
        command_ok(verify.arg(&staged_app))?;

        Ok(())
    }

    fn commit(mut self, restart: Restart) -> Result<ChildStdin, ()> {
        let parent = open_directory(self.current.parent().ok_or(())?)?;
        let payload = open_directory(&self.payload)?;
        let name = c_path(Path::new(self.current.file_name().ok_or(())?))?;
        let observed = fs::symlink_metadata(self.current).map_err(|_| ())?;
        if !observed.is_dir()
            || observed.dev() != self.original.dev()
            || observed.ino() != self.original.ino()
        {
            return Err(());
        }
        if !swap(&parent, &name, &payload) {
            return Err(());
        }

        // From this point the staged package is the previous installation.
        restart.arm().map_err(|()| {
            // Retain the recovery copy only if even the rollback failed.
            self.stage.keep = !swap(&parent, &name, &payload);
        })
    }
}

fn signature_requirement(
    team: Option<&str>,
    self_signed_sha1: Option<&str>,
) -> Result<Option<String>, ()> {
    // codesign treats a requirement starting with '=' as inline text.
    match (team.filter(|team| !team.is_empty()), self_signed_sha1) {
        (Some(team), None) => {
            if team.len() != 10
                || !team
                    .bytes()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            {
                return Err(());
            }
            Ok(Some(format!(
                r#"=identifier "{BUNDLE_ID}" and anchor apple generic and certificate leaf[field.1.2.840.113635.100.6.1.13] exists and certificate leaf[subject.OU] = "{team}""#
            )))
        }
        (None, Some(sha1)) => {
            if sha1.len() != 40
                || !sha1
                    .bytes()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_lowercase())
            {
                return Err(());
            }
            Ok(Some(format!(
                r#"=identifier "{BUNDLE_ID}" and certificate leaf = H"{sha1}""#
            )))
        }
        (None, None) => Ok(None),
        (Some(_), Some(_)) => Err(()),
    }
}

struct Staging {
    path: PathBuf,
    keep: bool,
}

impl Staging {
    fn create(parent: &Path) -> Result<Self, ()> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = parent.join(format!(".pp-update-{}-{sequence}", std::process::id()));
            match DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => {
                    let stage = Self { path, keep: false };
                    command_ok(
                        Command::new("/bin/chmod")
                            .env_clear()
                            .arg("-N")
                            .arg(&stage.path),
                    )?;
                    return Ok(stage);
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(_) => return Err(()),
            }
        }
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        if !self.keep {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

fn extract(archive: &Path, destination: &Path) -> Result<(), ()> {
    let mut parameter = OsString::from("PP_DESTINATION=");
    parameter.push(destination);
    // The sandbox limits writes regardless of how ditto interprets a ZIP member name.
    command_ok(
        Command::new("/usr/bin/sandbox-exec")
            .env_clear()
            .args(["-p", EXTRACTION_PROFILE, "-D"])
            .arg(parameter)
            .arg("/usr/bin/ditto")
            .args(["-x", "-k", "--qtn", "--noacl", "--nopersistRootless"])
            .arg(archive)
            .arg(destination),
    )
}

fn command_ok(command: &mut Command) -> Result<(), ()> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|_| ())?
        .success()
        .then_some(())
        .ok_or(())
}

fn check_tree(root: &Path) -> Result<(), ()> {
    if !fs::symlink_metadata(root)
        .is_ok_and(|entry| entry.is_dir() && entry.permissions().mode() & 0o6000 == 0)
    {
        return Err(());
    }
    let mut directories = vec![fs::read_dir(root).map_err(|_| ())?];
    while let Some(entries) = directories.last_mut() {
        let Some(entry) = entries.next() else {
            directories.pop();
            continue;
        };
        let path = entry.map_err(|_| ())?.path();
        let entry = fs::symlink_metadata(&path).map_err(|_| ())?;
        if entry.permissions().mode() & 0o6000 != 0 {
            return Err(());
        }
        if entry.is_dir() {
            directories.push(fs::read_dir(path).map_err(|_| ())?);
        } else if entry.file_type().is_symlink() {
            // Release dylib aliases point to a sibling file. Every hop must stay in the bundle.
            let target = path.read_link().map_err(|_| ())?;
            if !target
                .components()
                .all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
                || !path
                    .canonicalize()
                    .is_ok_and(|resolved| resolved.starts_with(root))
            {
                return Err(());
            }
        } else if !entry.is_file() || entry.nlink() != 1 {
            return Err(());
        }
    }
    Ok(())
}

// Rebuild the signed bundle in isolation. The final signature check also
// verifies the reused resource, even if it changed after the update check.
fn restore_model(current: &Path, staged: &Path) -> Result<(), ()> {
    let source = current.join(super::MODEL);
    let target = staged.join(super::MODEL);
    let parent = target.parent().ok_or(())?;
    if source.canonicalize().as_deref().ok() != Some(source.as_path())
        || !source.is_file()
        || parent.canonicalize().as_deref().ok() != Some(parent)
        || !matches!(target.symlink_metadata(), Err(e) if e.kind() == io::ErrorKind::NotFound)
    {
        return Err(());
    }
    fs::copy(source, target).map_err(|_| ())?;
    Ok(())
}

fn check_bundle(app: &Path, version: &str) -> Result<(), ()> {
    let info = app.join(INFO);
    if !fs::symlink_metadata(&info).is_ok_and(|entry| entry.is_file())
        || !fs::symlink_metadata(app.join(EXECUTABLE))
            .is_ok_and(|entry| entry.is_file() && entry.permissions().mode() & 0o111 != 0)
    {
        return Err(());
    }
    for (key, expected) in [
        ("CFBundleIdentifier", BUNDLE_ID),
        ("CFBundleExecutable", "PP"),
        ("CFBundlePackageType", "APPL"),
        ("CFBundleShortVersionString", version),
    ] {
        let result = Command::new("/usr/bin/plutil")
            .env_clear()
            .args([
                "-extract", key, "raw", "-expect", "string", "-n", "-o", "-", "--",
            ])
            .arg(&info)
            .output()
            .map_err(|_| ())?;
        if !result.status.success() || result.stdout != expected.as_bytes() {
            return Err(());
        }
    }
    Ok(())
}

fn preserve_quarantine(app: &Path, archive: &Path, current: &Path) -> Result<(), ()> {
    let app = c_path(app)?;
    if quarantine(&app)?.is_some() {
        return Ok(());
    }
    for source in [archive, current] {
        if let Some(value) = quarantine(&c_path(source)?)? {
            // Preserve an existing attribute and avoid following a replaced final component.
            let status = unsafe {
                libc::setxattr(
                    app.as_ptr(),
                    QUARANTINE.as_ptr(),
                    value.as_ptr().cast(),
                    value.len(),
                    0,
                    libc::XATTR_NOFOLLOW | libc::XATTR_CREATE,
                )
            };
            return (status == 0).then_some(()).ok_or(());
        }
    }
    Ok(())
}

fn quarantine(path: &CStr) -> Result<Option<Vec<u8>>, ()> {
    let size = unsafe {
        libc::getxattr(
            path.as_ptr(),
            QUARANTINE.as_ptr(),
            std::ptr::null_mut(),
            0,
            0,
            libc::XATTR_NOFOLLOW,
        )
    };
    if size == -1 && io::Error::last_os_error().raw_os_error() == Some(libc::ENOATTR) {
        return Ok(None);
    }
    if !(0..=64 * 1024).contains(&size) {
        return Err(());
    }
    let mut value = vec![0; size as usize];
    let read = unsafe {
        libc::getxattr(
            path.as_ptr(),
            QUARANTINE.as_ptr(),
            value.as_mut_ptr().cast(),
            value.len(),
            0,
            libc::XATTR_NOFOLLOW,
        )
    };
    (read == size).then_some(Some(value)).ok_or(())
}

fn c_path(path: &Path) -> Result<CString, ()> {
    CString::new(path.as_os_str().as_bytes()).map_err(|_| ())
}

fn open_directory(path: &Path) -> Result<File, ()> {
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
        .open(path)
        .map_err(|_| ())
}

fn swap(parent: &File, name: &CStr, payload: &File) -> bool {
    // Relative names are resolved against these open directories on the same volume.
    unsafe {
        libc::renameatx_np(
            parent.as_raw_fd(),
            name.as_ptr(),
            payload.as_raw_fd(),
            c"PP.app".as_ptr(),
            libc::RENAME_SWAP,
        ) == 0
    }
}

const WAIT_AND_RESTART: &str = r#"
IFS= read -r go && [ "$go" = commit ] || exit 0
while IFS= read -r ignored; do :; done
exec "$@"
"#;

struct Restart {
    input: Option<ChildStdin>,
    child: Child,
}

impl Restart {
    fn open_app(app: &Path) -> Result<Self, ()> {
        Self::new([OsStr::new("/usr/bin/open"), app.as_os_str()])
    }

    fn new<'a>(arguments: impl IntoIterator<Item = &'a OsStr>) -> Result<Self, ()> {
        let mut child = Command::new("/bin/sh")
            .env_clear()
            .args(["-c", WAIT_AND_RESTART, "pp-update"])
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| ())?;
        let input = child.stdin.take();
        Ok(Self { input, child })
    }

    fn arm(mut self) -> Result<ChildStdin, ()> {
        self.input
            .as_mut()
            .ok_or(())?
            .write_all(b"commit\n")
            .map_err(|_| ())?;
        self.input.take().ok_or(())
    }
}

impl Drop for Restart {
    fn drop(&mut self) {
        if let Some(input) = self.input.take() {
            drop(input);
            let _ = self.child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;
    use std::time::{Duration, Instant};

    #[test]
    fn self_signed_updates_require_the_pinned_leaf_and_bundle_identifier() {
        assert_eq!(
            signature_requirement(None, Some("0123456789ABCDEF0123456789ABCDEF01234567"))
                .unwrap()
                .as_deref(),
            Some(
                r#"=identifier "local.lilt.mac" and certificate leaf = H"0123456789ABCDEF0123456789ABCDEF01234567""#,
            )
        );
    }

    #[test]
    fn signature_requirements_reject_invalid_or_conflicting_configuration() {
        for sha1 in [
            "",
            "0123456789ABCDEF",
            "0123456789ABCDEF0123456789ABCDEF012345678",
            "0123456789ABCDEF0123456789ABCDEF0123456a",
            "0123456789ABCDEF0123456789ABCDEF0123456G",
        ] {
            assert_eq!(signature_requirement(None, Some(sha1)), Err(()));
        }
        assert_eq!(signature_requirement(Some("ABCD12345?"), None), Err(()));
        assert_eq!(
            signature_requirement(
                Some("ABCD123456"),
                Some("0123456789ABCDEF0123456789ABCDEF01234567"),
            ),
            Err(())
        );
    }

    #[test]
    fn developer_id_updates_require_the_apple_anchor_and_configured_team() {
        assert_eq!(
            signature_requirement(Some("ABCD123456"), None)
                .unwrap()
                .as_deref(),
            Some(
                r#"=identifier "local.lilt.mac" and anchor apple generic and certificate leaf[field.1.2.840.113635.100.6.1.13] exists and certificate leaf[subject.OU] = "ABCD123456""#,
            )
        );
        assert_eq!(signature_requirement(None, None), Ok(None));
        assert_eq!(signature_requirement(Some(""), None), Ok(None));
    }

    #[test]
    fn preflight_rejects_missing_targets_and_never_creates_files() {
        let tmp = Staging::create(&std::env::temp_dir().canonicalize().unwrap()).unwrap();
        let app = tmp.path.join(APP);
        let executable = app.join(EXECUTABLE);
        assert_eq!(target_for(&executable), Err(InstallError::Location));
        assert_eq!(
            check_destination(&tmp.path.join("missing/PP.app")),
            Err(InstallError::Staging)
        );
        fs::create_dir_all(executable.parent().unwrap()).unwrap();
        fs::write(&executable, b"fixture").unwrap();
        assert_eq!(target_for(&executable), Ok(app.clone()));
        assert_eq!(fs::read_dir(&tmp.path).unwrap().count(), 1);
        assert!(matches!(
            Replacement::prepare(&app, &tmp.path.join("missing.zip"), "1.0.0", false),
            Err(InstallError::Verification)
        ));
        assert_eq!(fs::read_dir(&tmp.path).unwrap().count(), 1);
    }

    #[test]
    fn bundle_allows_confined_dylib_aliases_and_rejects_external_links() {
        let tmp = Staging::create(&std::env::temp_dir().canonicalize().unwrap()).unwrap();
        let app = tmp.path.join(APP);
        fs::create_dir(&app).unwrap();
        fs::write(app.join("lib.1.dylib"), b"library").unwrap();
        symlink("lib.1.dylib", app.join("lib.dylib")).unwrap();
        assert_eq!(check_tree(&app), Ok(()));

        let outside = tmp.path.join("outside");
        fs::write(&outside, b"untouched").unwrap();
        let link = app.join("unsafe");
        symlink("../outside", &link).unwrap();
        assert_eq!(check_tree(&app), Err(()));
        fs::remove_file(&link).unwrap();
        fs::hard_link(&outside, &link).unwrap();
        assert_eq!(check_tree(&app), Err(()));
        assert_eq!(fs::read(outside).unwrap(), b"untouched");
    }

    #[test]
    fn extraction_sandbox_denies_writes_through_an_external_symlink() {
        let tmp = Staging::create(&std::env::temp_dir().canonicalize().unwrap()).unwrap();
        let destination = tmp.path.join("payload");
        fs::create_dir(&destination).unwrap();
        let outside = tmp.path.join("outside");
        fs::write(&outside, b"unchanged").unwrap();
        let link = destination.join("link");
        symlink(&outside, &link).unwrap();
        let parameter = format!("PP_DESTINATION={}", destination.display());
        let result = command_ok(
            Command::new("/usr/bin/sandbox-exec")
                .env_clear()
                .args([
                    "-p",
                    EXTRACTION_PROFILE,
                    "-D",
                    &parameter,
                    "/bin/sh",
                    "-c",
                    "echo changed > \"$1\"",
                    "test",
                ])
                .arg(link),
        );
        assert_eq!(result, Err(()));
        assert_eq!(fs::read(outside).unwrap(), b"unchanged");
    }

    fn staged_update(current: &Path) -> Replacement<'_> {
        let stage = Staging::create(current.parent().unwrap()).unwrap();
        let payload = stage.path.clone();
        fs::create_dir(payload.join(APP)).unwrap();
        fs::write(payload.join(APP).join("version"), b"new").unwrap();
        Replacement {
            current,
            original: current.metadata().unwrap(),
            stage,
            payload,
        }
    }

    #[test]
    fn restart_failure_rolls_back_the_swap_and_cleans_staging() {
        let tmp = Staging::create(&std::env::temp_dir().canonicalize().unwrap()).unwrap();
        let current = tmp.path.join(APP);
        fs::create_dir(&current).unwrap();
        fs::write(current.join("version"), b"old").unwrap();
        let pending = staged_update(&current);
        let payload = pending.payload.clone();
        let mut restart = Restart::new([OsStr::new("/usr/bin/false")]).unwrap();
        drop(restart.input.take());
        restart.child.wait().unwrap();
        assert!(pending.commit(restart).is_err());
        assert_eq!(fs::read(current.join("version")).unwrap(), b"old");
        assert!(!payload.exists());
    }

    #[test]
    fn swap_removes_the_old_app_and_restarts_after_the_exit_gate() {
        let tmp = Staging::create(&std::env::temp_dir().canonicalize().unwrap()).unwrap();
        let current = tmp.path.join(APP);
        fs::create_dir(&current).unwrap();
        fs::write(current.join("version"), b"old").unwrap();
        let pending = staged_update(&current);
        let payload = pending.payload.clone();
        let marker = tmp.path.join("restarted");
        let gate = pending
            .commit(Restart::new([OsStr::new("/usr/bin/touch"), marker.as_os_str()]).unwrap())
            .unwrap();
        assert_eq!(fs::read(current.join("version")).unwrap(), b"new");
        assert!(!payload.exists());
        assert!(!marker.exists());
        drop(gate);
        let deadline = Instant::now() + Duration::from_secs(2);
        while !marker.exists() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(marker.exists());
    }

    #[test]
    #[ignore = "requires an actual ZIP copied to PP_TEST_UPDATE_ARCHIVE and its PP_TEST_UPDATE_VERSION"]
    fn release_zip_can_be_staged_and_swapped_in_a_temporary_directory() {
        let archive = std::env::var("PP_TEST_UPDATE_ARCHIVE").unwrap();
        let version = std::env::var("PP_TEST_UPDATE_VERSION").unwrap();
        let tmp = Staging::create(&std::env::temp_dir().canonicalize().unwrap()).unwrap();
        let current = tmp.path.join(APP);
        fs::create_dir(&current).unwrap();
        fs::write(current.join("old-version"), b"old").unwrap();
        let value = b"0081;00000000;PPTest;";
        let path = c_path(&current).unwrap();
        assert_eq!(
            unsafe {
                libc::setxattr(
                    path.as_ptr(),
                    QUARANTINE.as_ptr(),
                    value.as_ptr().cast(),
                    value.len(),
                    0,
                    libc::XATTR_NOFOLLOW,
                )
            },
            0
        );
        // Resolve a real read-only view when available. Only copy its model into
        // the disposable fixture; never pass the live installation to prepare.
        let model = if let Some(exe) = std::env::var_os("PP_TEST_TRANSLOCATED_EXE") {
            let exe = PathBuf::from(exe);
            let view = exe.ancestors().nth(3).unwrap();
            assert_eq!(check_destination(view), Err(InstallError::Staging));
            let installed = target_for(&exe).unwrap();
            assert_ne!(installed, view);
            assert_eq!(installed, Path::new("/Applications/PP.app"));
            Some(installed.join(super::super::MODEL).into_os_string())
        } else {
            std::env::var_os("PP_TEST_UPDATE_MODEL")
        };
        if let Some(path) = &model {
            let destination = current.join(super::super::MODEL);
            fs::create_dir_all(destination.parent().unwrap()).unwrap();
            // The installed model may have changed after the download.
            fs::write(&destination, b"changed").unwrap();
            assert!(Replacement::prepare(&current, Path::new(&archive), &version, true).is_err());
            assert_eq!(fs::read(current.join("old-version")).unwrap(), b"old");
            fs::copy(path, destination).unwrap();
            let digest = super::super::download::model_digest(&current).unwrap();
            assert!(archive.ends_with(&format!("-delta-{digest}.zip")));
        }
        let replacement =
            Replacement::prepare(&current, Path::new(&archive), &version, model.is_some()).unwrap();
        let staged = c_path(&replacement.payload.join(APP)).unwrap();
        let staged_quarantine = quarantine(&staged).unwrap();
        assert!(staged_quarantine.is_some());
        let backup = replacement.payload.join(APP);
        let gate = replacement
            .commit(Restart::new([OsStr::new("/usr/bin/true")]).unwrap())
            .unwrap();
        assert!(!backup.exists());
        assert_eq!(check_bundle(&current, &version), Ok(()));
        assert_eq!(
            quarantine(&c_path(&current).unwrap()).unwrap(),
            staged_quarantine
        );
        drop(gate);
    }
}
