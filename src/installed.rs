use std::ffi::{CStr, CString, OsStr, OsString};
use std::fs;
use std::mem::MaybeUninit;
use std::os::unix::{ffi::OsStrExt, fs::MetadataExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const EXECUTABLE: &str = "Contents/MacOS/PP";
const TRANSLOCATION_ROOT: &str = "/private/var/folders";

pub fn current_app() -> Option<PathBuf> {
    app_for_executable(&std::env::current_exe().ok()?)
}

pub(crate) fn app_for_executable(executable: &Path) -> Option<PathBuf> {
    let executable = executable.canonicalize().ok()?;
    let app = bundle_root(&executable)?;
    let mount = Mount::read(&executable)?;
    if mount.kind != "nullfs" {
        return (!app.starts_with(TRANSLOCATION_ROOT)
            || !app
                .components()
                .any(|part| part.as_os_str() == "AppTranslocation"))
        .then(|| app.to_path_buf());
    }

    let original = mount.original(app)?;
    let original_executable = original.join(EXECUTABLE);
    if original.canonicalize().ok()? != original
        || original_executable.canonicalize().ok()? != original_executable
        || !same_backing_files(app, &original)
    {
        return None;
    }
    let signed = Command::new("/usr/bin/codesign")
        .env_clear()
        .args(["--verify", "--strict"])
        .arg(&original_executable)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .ok()?
        .success();
    // Recheck the backing files after verification in case the app was replaced.
    (signed && same_backing_files(app, &original)).then_some(original)
}

fn bundle_root(executable: &Path) -> Option<&Path> {
    let app = executable.ancestors().nth(3)?;
    (app.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("app"))
        && executable.strip_prefix(app).ok()? == Path::new(EXECUTABLE))
    .then_some(app)
}

fn same_backing_files(translocated: &Path, original: &Path) -> bool {
    let same_inode = |view: &Path, backing: &Path, is_file: bool| {
        let view = fs::symlink_metadata(view);
        let backing = fs::symlink_metadata(backing);
        matches!((view, backing), (Ok(view), Ok(backing))
            if view.ino() == backing.ino()
                && if is_file { view.is_file() && backing.is_file() }
                    else { view.is_dir() && backing.is_dir() })
    };
    // nullfs supplies its own device number but preserves the underlying inode.
    same_inode(translocated, original, false)
        && same_inode(
            &translocated.join(EXECUTABLE),
            &original.join(EXECUTABLE),
            true,
        )
        && matches!(
            (fs::read(translocated.join(EXECUTABLE)), fs::read(original.join(EXECUTABLE))),
            (Ok(view), Ok(backing)) if view == backing
        )
}

struct Mount {
    kind: OsString,
    location: PathBuf,
    source: PathBuf,
    flags: u32,
}

impl Mount {
    fn read(path: &Path) -> Option<Self> {
        fn field<const N: usize>(raw: [libc::c_char; N]) -> Option<OsString> {
            let bytes = raw.map(|byte| byte as u8);
            let value = CStr::from_bytes_until_nul(&bytes).ok()?;
            Some(OsStr::from_bytes(value.to_bytes()).to_owned())
        }

        let path = CString::new(path.as_os_str().as_bytes()).ok()?;
        let mut stat = MaybeUninit::<libc::statfs>::uninit();
        // A successful call initializes the output structure. Field decoding stays bounded.
        if unsafe { libc::statfs(path.as_ptr(), stat.as_mut_ptr()) } != 0 {
            return None;
        }
        let stat = unsafe { stat.assume_init() };
        Some(Self {
            kind: field(stat.f_fstypename)?,
            location: field(stat.f_mntonname)?.into(),
            source: field(stat.f_mntfromname)?.into(),
            flags: stat.f_flags,
        })
    }

    fn original(&self, app: &Path) -> Option<PathBuf> {
        let mount_parent = self.location.parent()?;
        let relative_app = app.strip_prefix(&self.location).ok()?;
        let name = app.file_name()?;
        let required_flags = (libc::MNT_RDONLY | libc::MNT_LOCAL) as u32;
        (self.flags & required_flags == required_flags
            && mount_parent.starts_with(TRANSLOCATION_ROOT)
            && mount_parent.ends_with("T/AppTranslocation")
            && relative_app == Path::new("d").join(name)
            && self.source.is_absolute()
            && self.source.file_name() == Some(name))
        .then(|| self.source.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_only_the_mounted_app_and_exact_source() {
        let location = PathBuf::from("/private/var/folders/a/b/T/AppTranslocation/uuid");
        let mut mount = Mount {
            kind: "nullfs".into(),
            location: location.clone(),
            source: "/Applications/PP.app".into(),
            flags: (libc::MNT_RDONLY | libc::MNT_LOCAL) as u32,
        };
        let app = location.join("d/PP.app");
        assert_eq!(
            mount.original(&app),
            Some(PathBuf::from("/Applications/PP.app"))
        );
        assert!(
            mount
                .original(&location.join("d/Other.app/PP.app"))
                .is_none()
        );
        mount.source = "/Applications/Other.app".into();
        assert!(mount.original(&app).is_none());
        mount.source = "PP.app".into();
        assert!(mount.original(&app).is_none());
        mount.source = "/Applications/PP.app".into();
        mount.flags = libc::MNT_LOCAL as u32;
        assert!(mount.original(&app).is_none());
    }

    #[test]
    fn accepts_only_the_expected_executable_inside_a_bundle() {
        assert_eq!(
            bundle_root(Path::new("/Applications/Renamed.app/Contents/MacOS/PP")),
            Some(Path::new("/Applications/Renamed.app"))
        );
        assert!(bundle_root(Path::new("/Applications/PP.app/MacOS/PP")).is_none());
        assert!(bundle_root(Path::new("/Applications/PP.app/Contents/MacOS/Other")).is_none());
        assert!(bundle_root(Path::new("/Applications/PP/Contents/MacOS/PP")).is_none());
    }
}
