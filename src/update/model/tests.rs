use super::*;

#[test]
fn only_signed_model_manifests_are_accepted() {
    let fixture = Fixture::new();
    let manifest = fixture.pack(1);
    let offer = Offer::parse(&manifest, &fixture.key).unwrap();
    assert_eq!(offer.revision, 1);
    assert_eq!(offer.size, 1 << 20);
    assert!(Offer::parse(&manifest, PUBLIC_KEY).is_err());
    let altered = String::from_utf8(manifest)
        .unwrap()
        .replace("model", "other");
    assert!(Offer::parse(altered.as_bytes(), &fixture.key).is_err());
}

struct Fixture {
    dir: tempfile::TempDir,
    key: Vec<u8>,
    private: tempfile::NamedTempFile,
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path();
        for path in ["assets", "scripts", "support"] {
            fs::create_dir(base.join(path)).unwrap();
        }
        fs::copy(
            "scripts/pack-resource.py",
            base.join("scripts/pack-resource.py"),
        )
        .unwrap();
        let key_path = base.join("assets/resource-public.pem");
        let private = tempfile::NamedTempFile::new().unwrap();
        let status = Command::new("/usr/bin/openssl")
            .args(["genrsa", "-out"])
            .arg(private.path())
            .arg("2048")
            .output()
            .unwrap();
        assert!(status.status.success());
        assert!(
            Command::new("/usr/bin/openssl")
                .args(["rsa", "-in"])
                .arg(private.path())
                .args(["-pubout", "-out"])
                .arg(&key_path)
                .output()
                .unwrap()
                .status
                .success()
        );
        let mut model = b"GGUF\x03\0\0\0".to_vec();
        model.resize(1 << 20, 0);
        fs::write(base.join("input.gguf"), model).unwrap();
        Self {
            key: fs::read(key_path).unwrap(),
            private,
            dir,
        }
    }

    fn pack(&self, revision: u32) -> Vec<u8> {
        let base = self.dir.path();
        let output = base.join(revision.to_string());
        let result = Command::new("python3")
            .current_dir(base)
            .arg("scripts/pack-resource.py")
            .arg(revision.to_string())
            .args(["input.gguf", "--signing-key"])
            .arg(self.private.path())
            .arg("--output-dir")
            .arg(&output)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        fs::read(output.join("model.json")).unwrap()
    }

    fn support(&self) -> PathBuf {
        self.dir.path().join("support")
    }

    fn apply(
        &self,
        manifest: &[u8],
        probe: bool,
        progress: impl FnMut(u8) -> bool,
    ) -> Result<(), ()> {
        let offer = Offer::parse(manifest, &self.key)?;
        let mut request = Command::new("/bin/cat");
        request.arg(self.dir.path().join("input.gguf"));
        let data = download::fetch_archive(offer.size, &offer.sha256, progress, request)?;
        activate(&self.support(), &offer, data, &self.key, |_| probe)
    }
}

#[test]
fn bad_payload_or_incompatible_model_preserves_the_working_copy() {
    let fixture = Fixture::new();
    let first = fixture.pack(1);
    fixture.apply(&first, true, |_| true).unwrap();
    let support = fixture.support();
    let revision = || installed(&support, &fixture.key).unwrap().revision;
    assert_eq!(revision(), 1);
    let second = fixture.pack(2);
    assert!(fixture.apply(&second, false, |_| true).is_err());
    assert!(fixture.apply(&second, true, |p| p < 100).is_err());
    assert_eq!(revision(), 1);
    fixture.apply(&second, true, |_| true).unwrap();
    assert_eq!(revision(), 2);
    assert!(fixture.apply(&first, true, |_| true).is_err());
    fs::write(fixture.dir.path().join("input.gguf"), vec![0; 1 << 20]).unwrap();
    assert!(fixture.apply(&second, true, |_| true).is_err());
    assert_eq!(revision(), 2);
    assert_eq!(fs::read_dir(&support).unwrap().count(), 1);
    fs::write(support.join(ACTIVE).join("model.gguf"), b"truncated").unwrap();
    assert!(installed(&support, &fixture.key).is_none());
}

#[test]
fn a_replaced_file_loses_its_verified_status_and_can_be_repaired() {
    let fixture = Fixture::new();
    let manifest = fixture.pack(1);
    let store = Store::new(fixture.support());
    fixture.apply(&manifest, true, |_| true).unwrap();
    let original = store.verified(&fixture.key).unwrap();
    fs::write(original, vec![42; 1 << 20]).unwrap();
    assert!(store.verified(&fixture.key).is_none());
    fixture.apply(&manifest, true, |_| true).unwrap();
    assert!(store.verified(&fixture.key).is_some());
}

#[test]
fn an_update_never_discards_unrecognized_files() {
    let fixture = Fixture::new();
    let support = fixture.support();
    let dir = support.join(ACTIVE);
    fs::create_dir(&dir).unwrap();
    let unrelated = dir.join("personal");
    fs::write(&unrelated, b"keep").unwrap();
    assert!(fixture.apply(&fixture.pack(1), true, |_| true).is_err());
    let stage = support.join(".pp-model-abcdef");
    fs::create_dir(&stage).unwrap();
    fs::write(stage.join(MODEL), b"partial").unwrap();
    cleanup(&support);
    assert!(!stage.exists());
    assert_eq!(fs::read(unrelated).unwrap(), b"keep");
}
