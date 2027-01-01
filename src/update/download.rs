use super::release::{self, Release};
use std::{
    ffi::{CString, OsString},
    fs::{File, OpenOptions},
    io::{Read, Seek},
    os::{
        fd::AsRawFd,
        unix::{ffi::OsStringExt, fs::OpenOptionsExt},
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const LATEST_URL: &str = "https://api.github.com/repos/Sigma711/pp/releases/latest";
const METADATA_MAX: usize = 1024 * 1024;
const DOWNLOAD_MAX: u64 = 4 * 1024 * 1024 * 1024;
const POLL_INTERVAL: Duration = Duration::from_millis(200);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(1800);
const HASH_TIMEOUT: Duration = Duration::from_secs(300);

pub struct Archive {
    path: PathBuf,
    directory: PathBuf,
}

impl Archive {
    fn create() -> Result<Self, ()> {
        let template = std::env::temp_dir()
            .canonicalize()
            .map_err(|_| ())?
            .join("pp-update.XXXXXXXX");
        let mut template = CString::new(template.into_os_string().into_vec())
            .map_err(|_| ())?
            .into_bytes_with_nul();
        if unsafe { libc::mkdtemp(template.as_mut_ptr().cast()) }.is_null() {
            return Err(());
        }
        template.pop();
        let directory = PathBuf::from(OsString::from_vec(template));
        Ok(Self {
            path: directory.join("pp-update.zip"),
            directory,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Archive {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
        let _ = std::fs::remove_dir(&self.directory);
    }
}

#[allow(clippy::result_unit_err)]
pub fn latest() -> Result<Option<Release>, ()> {
    let output = curl()
        .args([
            "--max-time",
            "15",
            "--max-filesize",
            &METADATA_MAX.to_string(),
            "--header",
            "Accept: application/vnd.github+json",
            "--write-out",
            "\n%{http_code}",
            "--",
            LATEST_URL,
        ])
        .output()
        .map_err(|_| ())?;
    if !output.status.success() {
        return Err(());
    }
    parse_latest_output(&output.stdout, env!("CARGO_PKG_VERSION"))
}

fn parse_latest_output(output: &[u8], current: &str) -> Result<Option<Release>, ()> {
    let (body, status) = output.split_last_chunk::<4>().ok_or(())?;
    if body.len() > METADATA_MAX {
        return Err(());
    }
    match status {
        b"\n404" => Ok(None),
        b"\n200" => release::parse(body, current, || {
            model_digest(&crate::installed::current_app()?)
        }),
        _ => Err(()),
    }
}

pub(super) fn model_digest(app: &Path) -> Option<String> {
    let path = app.join(super::MODEL);
    if !path.symlink_metadata().ok()?.is_file() || path.canonicalize().ok()? != path {
        return None;
    }
    digest(&path)
}

pub(super) fn digest(path: &Path) -> Option<String> {
    let output = Command::new("/usr/bin/openssl")
        .env_clear()
        .args(["dgst", "-sha256", "-binary"])
        .stdin(File::open(path).ok()?)
        .output()
        .ok()?;
    if !output.status.success() || output.stdout.len() != 32 {
        return None;
    }
    Some(
        output
            .stdout
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect(),
    )
}

/// Reports 0–99 while downloading and 100 while verifying the archive.
#[allow(clippy::result_unit_err)]
pub fn fetch(release: &Release, progress: impl FnMut(u8) -> bool) -> Result<Archive, ()> {
    fetch_asset(&release.url, release.size, &release.sha256, progress)
}

pub(super) fn fetch_asset(
    url: &str,
    size: u64,
    sha256: &str,
    progress: impl FnMut(u8) -> bool,
) -> Result<Archive, ()> {
    let mut download = curl();
    download
        .args([
            "--fail",
            "--location",
            "--max-redirs",
            "3",
            "--max-time",
            &DOWNLOAD_TIMEOUT.as_secs().to_string(),
            "--speed-limit",
            "1",
            "--speed-time",
            "30",
            "--max-filesize",
            &size.to_string(),
            "--",
        ])
        .arg(url);
    fetch_archive(size, sha256, progress, download)
}

pub(super) fn curl() -> Command {
    let mut command = Command::new("/usr/bin/curl");
    command
        .env_clear()
        .args([
            "-q",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--silent",
            "--user-agent",
            concat!("PP/", env!("CARGO_PKG_VERSION")),
            "--connect-timeout",
            "10",
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    command
}

pub(super) fn fetch_archive(
    size: u64,
    sha256: &str,
    mut progress: impl FnMut(u8) -> bool,
    mut download: Command,
) -> Result<Archive, ()> {
    if !(1..=DOWNLOAD_MAX).contains(&size) || !progress(0) {
        return Err(());
    }

    let archive = Archive::create()?;
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(archive.path())
        .map_err(|_| ())?;
    let written = || file.metadata().map(|value| value.len()).map_err(|_| ());
    let mut child = Running(
        download
            .stdout(file.try_clone().map_err(|_| ())?)
            .spawn()
            .map_err(|_| ())?,
    );
    child.wait(DOWNLOAD_TIMEOUT, || {
        let received = written()?;
        if received > size {
            return Err(());
        }
        let percent = (received * 100 / size).min(99) as u8;
        progress(percent).then_some(()).ok_or(())
    })?;
    if written()? != size || !progress(100) {
        return Err(());
    }

    file.rewind().map_err(|_| ())?;
    verify(&file, sha256, &mut progress)?;
    quarantine(&file)?;
    Ok(archive)
}

fn verify(file: &File, expected: &str, progress: &mut impl FnMut(u8) -> bool) -> Result<(), ()> {
    let mut child = Running(
        Command::new("/usr/bin/shasum")
            .env_clear()
            .args(["-a", "256"])
            .stdin(file.try_clone().map_err(|_| ())?)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| ())?,
    );
    child.wait(HASH_TIMEOUT, || progress(100).then_some(()).ok_or(()))?;
    let mut output = String::new();
    child
        .0
        .stdout
        .take()
        .ok_or(())?
        .take(70)
        .read_to_string(&mut output)
        .map_err(|_| ())?;
    (output.strip_suffix("  -\n") == Some(expected))
        .then_some(())
        .ok_or(())
}

fn quarantine(file: &File) -> Result<(), ()> {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| ())?
        .as_secs();
    let attribute = format!("0081;{time:x};PP;");
    let result = unsafe {
        libc::fsetxattr(
            file.as_raw_fd(),
            c"com.apple.quarantine".as_ptr(),
            attribute.as_ptr().cast(),
            attribute.len(),
            0,
            0,
        )
    };
    (result == 0).then_some(()).ok_or(())
}

struct Running(Child);

impl Running {
    fn wait(
        &mut self,
        timeout: Duration,
        mut tick: impl FnMut() -> Result<(), ()>,
    ) -> Result<(), ()> {
        let started = Instant::now();
        loop {
            if let Some(status) = self.0.try_wait().map_err(|_| ())? {
                return status.success().then_some(()).ok_or(());
            }
            if started.elapsed() >= timeout {
                return Err(());
            }
            thread::sleep(POLL_INTERVAL);
            tick()?;
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    const ABC_SHA256: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    fn archive(size: u64, sha256: &str) -> Release {
        Release {
            reuse_model: false,
            notes: String::new(),
            version: "1.2.3".into(),
            url: "https://example.invalid".into(),
            size,
            sha256: sha256.into(),
        }
    }

    fn output(script: &str) -> Command {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", script]);
        command
    }

    #[test]
    fn accepts_404_without_an_update_and_rejects_other_http_errors() {
        assert_eq!(parse_latest_output(b"{}\n404", "0.1.0"), Ok(None));
        for response in [b"{}\n403".as_slice(), b"{}\n500", b"{}\n200", b"", b"{}200"] {
            assert_eq!(parse_latest_output(response, "0.1.0"), Err(()));
        }
        let mut oversized = vec![b'x'; METADATA_MAX + 1];
        oversized.extend_from_slice(b"\n404");
        assert_eq!(parse_latest_output(&oversized, "0.1.0"), Err(()));
    }

    #[test]
    fn download_is_verified_quarantined_private_and_removed_when_dropped() {
        let mut reported = Vec::new();
        let archive = fetch_archive(
            3,
            ABC_SHA256,
            |percent| {
                reported.push(percent);
                true
            },
            output("printf abc"),
        )
        .unwrap();
        assert_eq!(std::fs::read(archive.path()).unwrap(), b"abc");
        assert_eq!(reported.first(), Some(&0));
        assert!(reported.windows(2).all(|pair| pair[0] <= pair[1]));
        assert_eq!(reported.last(), Some(&100));

        let path = archive.path().to_owned();
        let directory = path.parent().unwrap();
        assert_eq!(
            directory.metadata().unwrap().permissions().mode() & 0o777,
            0o700
        );
        let file = File::open(&path).unwrap();
        assert_eq!(file.metadata().unwrap().permissions().mode() & 0o777, 0o600);
        let mut quarantine = [0u8; 128];
        let length = unsafe {
            libc::fgetxattr(
                file.as_raw_fd(),
                c"com.apple.quarantine".as_ptr(),
                quarantine.as_mut_ptr().cast(),
                quarantine.len(),
                0,
                0,
            )
        };
        assert!(length > 0);
        assert!(quarantine[..length as usize].starts_with(b"0081;"));
        drop(archive);
        assert!(!path.exists());
        assert!(!directory.exists());
    }

    #[test]
    fn rejects_wrong_sizes_hashes_and_process_failures() {
        let wrong_hash = "ca7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        for (release, script) in [
            (archive(3, wrong_hash), "printf abc"),
            (archive(4, ABC_SHA256), "printf abc"),
            (archive(2, ABC_SHA256), "printf abc"),
            (archive(3, ABC_SHA256), "printf abc; exit 1"),
        ] {
            assert!(
                fetch_archive(release.size, &release.sha256, |_| true, output(script)).is_err()
            );
        }
    }

    #[test]
    fn cancellation_reaps_an_active_download_and_can_refuse_verification() {
        let mut calls = 0;
        let began = Instant::now();
        let result = fetch_archive(
            3,
            ABC_SHA256,
            |_| {
                calls += 1;
                calls < 2
            },
            output("exec /bin/sleep 10"),
        );
        assert!(result.is_err());
        assert_eq!(calls, 2);
        assert!(began.elapsed() < Duration::from_secs(3));

        let result = fetch_archive(
            3,
            ABC_SHA256,
            |progress| progress < 100,
            output("printf abc"),
        );
        assert!(result.is_err());
    }
}
