use serde::Deserialize;
use std::cmp::Ordering;

const DOWNLOAD_BASE: &str = "https://github.com/Sigma711/pp/releases/download";
const MAX_ASSET_BYTES: u64 = 4 * 1024 * 1024 * 1024;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Release {
    pub notes: String,
    pub reuse_model: bool,
    pub version: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Deserialize)]
struct Latest {
    body: Option<String>,
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    size: u64,
    digest: Option<String>,
}

/// Returns validated metadata of a newer stable ARM64 release, if one exists.
#[allow(clippy::result_unit_err)]
pub fn parse(
    bytes: &[u8],
    current: &str,
    model_digest: impl FnOnce() -> Option<String>,
) -> Result<Option<Release>, ()> {
    let latest: Latest = serde_json::from_slice(bytes).map_err(|_| ())?;
    if latest.draft || latest.prerelease {
        return Err(());
    }
    let version = latest.tag_name.strip_prefix('v').ok_or(())?;
    let candidate = stable_version(version).ok_or(())?;
    let current = stable_version(current.strip_prefix('v').unwrap_or(current)).ok_or(())?;
    if compare_versions(candidate, current) != Ordering::Greater {
        return Ok(None);
    }

    let base = format!("PP-{version}-macOS-arm64");
    let unique = |name: &str| {
        let mut matches = latest.assets.iter().filter(|a| a.name == name);
        let asset = matches.next();
        if matches.next().is_some() {
            return Err(());
        }
        Ok(asset)
    };
    let full = unique(&format!("{base}.zip"))?.ok_or(())?;
    let prefix = format!("{base}-delta-");
    let mut asset = full;
    // Hash only when a newer release offers a model-free archive.
    if latest.assets.iter().any(|a| a.name.starts_with(&prefix))
        && let Some(hash) = model_digest()
        && let Some(delta) = unique(&format!("{prefix}{hash}.zip"))?
        && delta.size < full.size
    {
        asset = delta;
    }
    let url = format!("{DOWNLOAD_BASE}/{}/{}", latest.tag_name, asset.name);
    if asset.browser_download_url != url || !(1..=MAX_ASSET_BYTES).contains(&asset.size) {
        return Err(());
    }
    let sha256 = asset
        .digest
        .as_deref()
        .and_then(|digest| digest.strip_prefix("sha256:"))
        .filter(|digest| digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .ok_or(())?
        .to_ascii_lowercase();

    Ok(Some(Release {
        reuse_model: asset.name.starts_with(&prefix),
        notes: latest.body.unwrap_or_default(),
        version: version.to_owned(),
        url,
        size: asset.size,
        sha256,
    }))
}

fn stable_version(version: &str) -> Option<[&str; 3]> {
    let mut components = version.split('.');
    let version = [components.next()?, components.next()?, components.next()?];
    if components.next().is_some()
        || !version.iter().all(|part| {
            !part.is_empty()
                && part.bytes().all(|byte| byte.is_ascii_digit())
                && (part.len() == 1 || !part.starts_with('0'))
        })
    {
        return None;
    }
    Some(version)
}

fn compare_versions(left: [&str; 3], right: [&str; 3]) -> Ordering {
    for (left, right) in left.into_iter().zip(right) {
        // Canonical decimal components can be compared without integer overflow.
        let order = left.len().cmp(&right.len()).then_with(|| left.cmp(right));
        if order != Ordering::Equal {
            return order;
        }
    }
    Ordering::Equal
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    const SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    const URL: &str =
        "https://github.com/Sigma711/pp/releases/download/v1.10.2/PP-1.10.2-macOS-arm64.zip";

    fn latest() -> Value {
        json!({
            "tag_name": "v1.10.2",
            "draft": false,
            "prerelease": false,
            "assets": [{
                "name": "PP-1.10.2-macOS-arm64.zip",
                "browser_download_url": URL,
                "size": 220_000_000,
                "digest": format!("sha256:{SHA}")
            }, {
                "name": "SHA256SUMS",
                "browser_download_url": "https://github.com/Sigma711/pp/releases/download/v1.10.2/SHA256SUMS",
                "size": 123,
                "digest": null
            }]
        })
    }

    fn read(document: &Value, current: &str) -> Result<Option<Release>, ()> {
        parse(&serde_json::to_vec(document).unwrap(), current, || None)
    }

    #[test]
    fn selects_a_smaller_update_only_for_the_matching_model() {
        let mut document = latest();
        let name = format!("PP-1.10.2-macOS-arm64-delta-{SHA}.zip");
        let url = format!("{DOWNLOAD_BASE}/v1.10.2/{name}");
        document["assets"][1] = json!({
            "name": name, "browser_download_url": url,
            "size": 10_000_000, "digest": format!("sha256:{SHA}")
        });
        let select = |doc: &Value, model| {
            parse(&serde_json::to_vec(doc).unwrap(), "1.0.0", || model)
                .unwrap()
                .unwrap()
        };
        let selected = select(&document, Some(SHA.to_string()));
        assert!(selected.reuse_model);
        assert_eq!(selected.url, url);
        assert_eq!(selected.size, 10_000_000);
        assert_eq!(select(&document, None).url, URL);
        assert_eq!(select(&document, Some("a".repeat(64))).url, URL);
        document["assets"][1]["size"] = json!(300_000_000);
        assert!(!select(&document, Some(SHA.to_string())).reuse_model);
        document["assets"][1]["size"] = json!(10_000_000);
        document["assets"][1]["browser_download_url"] = json!("https://example.org/bad");
        assert!(
            parse(&serde_json::to_vec(&document).unwrap(), "1.0.0", || Some(
                SHA.to_string()
            ))
            .is_err()
        );
    }

    #[test]
    fn accepts_the_canonical_arm64_asset_with_numeric_version_ordering() {
        assert_eq!(
            read(&latest(), "1.9.20"),
            Ok(Some(Release {
                reuse_model: false,
                notes: String::new(),
                version: "1.10.2".into(),
                url: URL.into(),
                size: 220_000_000,
                sha256: SHA.into(),
            })),
        );
    }

    #[test]
    fn carries_the_release_body_even_when_notes_are_optional() {
        let mut document = latest();
        for (body, expected) in [
            (
                json!("### New features\n- Hello"),
                "### New features\n- Hello",
            ),
            (Value::Null, ""),
        ] {
            document["body"] = body;
            assert_eq!(read(&document, "1.0.0").unwrap().unwrap().notes, expected);
        }
    }

    #[test]
    fn does_not_offer_the_installed_version_or_a_downgrade() {
        for current in ["1.10.2", "v1.10.2", "1.10.3", "1.11.0", "2.0.0"] {
            assert_eq!(read(&latest(), current), Ok(None), "{current}");
        }
    }

    #[test]
    fn rejects_noncanonical_or_unstable_versions() {
        for tag in [
            "1.10.2",
            "V1.10.2",
            "v01.10.2",
            "v1.010.2",
            "v1.10.02",
            "v1.10",
            "v1.10.2.0",
            "v1.10.2-beta.1",
            "v1.10.2+git",
            "v 1.10.2",
            "v１.10.2",
            "v1..2",
        ] {
            let mut document = latest();
            document["tag_name"] = json!(tag);
            assert_eq!(read(&document, "0.1.0"), Err(()), "{tag}");
        }
        assert_eq!(read(&latest(), "1.9"), Err(()));
    }

    #[test]
    fn rejects_drafts_prereleases_and_incomplete_release_metadata() {
        for flag in ["draft", "prerelease"] {
            let mut document = latest();
            document[flag] = json!(true);
            assert_eq!(read(&document, "1.0.0"), Err(()), "{flag}");
            document.as_object_mut().unwrap().remove(flag);
            assert_eq!(read(&document, "1.0.0"), Err(()), "{flag}");
        }
        assert_eq!(parse(b"not JSON", "1.0.0", || None), Err(()));
        assert_eq!(
            parse(br#"{ "tag_name": "v1.10.2", "tag_name": "v1.0.0", "draft": false, "prerelease": false, "assets": [] }"#, "2.0.0", || None),
            Err(()),
        );
    }

    #[test]
    fn requires_exactly_one_correctly_named_asset() {
        let mut document = latest();
        document["assets"][0]["name"] = json!("PP-1.10.2-macOS-x64.zip");
        assert_eq!(read(&document, "1.0.0"), Err(()));
        let mut document = latest();
        let duplicate = document["assets"][0].clone();
        document["assets"].as_array_mut().unwrap().push(duplicate);
        assert_eq!(read(&document, "1.0.0"), Err(()));
    }

    #[test]
    fn rejects_any_url_except_the_exact_https_release_path() {
        let variants = [
            URL.replace("https:", "http:"),
            URL.replace("github.com", "github.com.example.org"),
            URL.replace("github.com", "github.com:443"),
            URL.replace("github.com", "github.com@evil.example.org"),
            URL.replace("Sigma711/pp", "other/pp"),
            URL.replace("/v1.10.2/", "/v1.10.1/"),
            URL.replace("macOS-arm64", "macOS-x64"),
            URL.replace("PP-", "%50P-"),
            format!("{URL}?download=1"),
            format!("{URL}#file"),
            format!(" {URL}"),
        ];
        for url in variants {
            let mut document = latest();
            document["assets"][0]["browser_download_url"] = json!(url);
            assert_eq!(read(&document, "1.0.0"), Err(()), "{url}");
        }
    }

    #[test]
    fn enforces_a_positive_integer_size_at_most_four_gibibytes() {
        let mut document = latest();
        document["assets"][0]["size"] = json!(4_294_967_296u64);
        assert_eq!(
            read(&document, "1.0.0").unwrap().unwrap().size,
            4_294_967_296
        );
        for size in [
            json!(0),
            json!(-1),
            json!(4_294_967_297u64),
            json!("42"),
            json!(0.5),
        ] {
            document["assets"][0]["size"] = size.clone();
            assert_eq!(read(&document, "1.0.0"), Err(()), "{size}");
        }
    }

    #[test]
    fn requires_exactly_64_hex_digits_with_the_sha256_prefix() {
        let mut document = latest();
        document["assets"][0]["digest"] = json!(format!("sha256:{}", SHA.to_ascii_uppercase()));
        assert_eq!(read(&document, "1.0.0").unwrap().unwrap().sha256, SHA);
        for digest in [
            Value::Null,
            json!(SHA),
            json!(format!("sha512:{SHA}")),
            json!(format!("sha256:{}x", &SHA[..63])),
            json!(format!("sha256:{}", &SHA[..63])),
            json!(format!("sha256:{SHA}0")),
            json!(format!("sha256:{SHA} ")),
        ] {
            document["assets"][0]["digest"] = digest.clone();
            assert_eq!(read(&document, "1.0.0"), Err(()), "{digest}");
        }
        document["assets"][0]
            .as_object_mut()
            .unwrap()
            .remove("digest");
        assert_eq!(read(&document, "1.0.0"), Err(()));
    }
}
