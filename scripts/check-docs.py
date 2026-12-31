"""Check the published guides against the app and localized release notes."""

import plistlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DOCS = ROOT / "docs"
LANGUAGES = (DOCS / "languages.txt").read_text().splitlines()
CODES = [row.split("|")[0] for row in LANGUAGES]
GUIDES = ("README.md", "CHANGELOG.md", "CONTRIBUTING.md", "SECURITY.md",
          "THIRD_PARTY.md", "testing.md")


def require(condition, message):
    if not condition:
        sys.exit(message)


def sections(text):
    """Compare versions, categories and bullet counts independently of prose."""
    releases = []
    for part in re.split(r"^## ", text, flags=re.M)[1:]:
        groups = []
        for group in re.split(r"^### ", part, flags=re.M)[1:]:
            groups.append((group[:1], len(re.findall(r"^- ", group, re.M))))
        releases.append((part.splitlines()[0], groups))
    return releases


def check_guide(path):
    text = path.read_text()
    require(re.search(r"^# ", text, re.M) and len(text.splitlines()) >= 5, path)
    for link in re.findall(r"\]\(([^)\s]+)\)", text):
        if not link.startswith(("https://", "mailto:", "#")):
            target = path.parent / link.split("#")[0]
            require(target.exists(), f"{path}: broken link {link}")
    return text


def check_labels(code, text):
    """Catch renamed controls before publishing stale instructions."""
    labels = {}
    for table in (ROOT / "resources" / f"{code}.lproj").glob("*.strings"):
        labels.update(re.findall(r'^"(.+?)" = "(.*)";', table.read_text(), re.M))
    for key in ("Translate Selected Text", "Translate Clipboard", "Use Language Rules",
                "Copy Uninserted Text", "Use Previous Context in Long Texts",
                "Allow Accessibility Access…", "Close All Translations",
                "Remap Microphone Key to F5…", "Translate Dictation",
                "Dictation Language", "About PP"):
        require(key in labels and labels[key] in text, f"{code}: check README label for {key}")


def main():
    locales = {p.stem for p in (ROOT / "resources").glob("*.lproj")}
    require(CODES[0] == "en" and len(CODES) == len(locales) and set(CODES) == locales,
            "docs/languages.txt must match the app languages, English first")
    version = plistlib.loads((ROOT / "Info.plist").read_bytes())["CFBundleShortVersionString"]
    require(f'version = "{version}"' in (ROOT / "Cargo.toml").read_text().split("[dependencies]")[0],
            "Cargo and app versions differ")
    expected = sections((ROOT / "CHANGELOG.md").read_text())
    require(expected[0][0] == version, "Current release notes must come first")
    for tag, groups in expected:
        require([icon for icon, _ in groups] == ["✨", "🛠", "🩹"]
                and all(count for _, count in groups), f"Incomplete release {tag}")
    runtime = re.search(r'RUNTIME_RELEASE = "([^"]+)"', (ROOT / "fetch-model.sh").read_text())
    require(runtime, "Cannot find the pinned runtime release")
    for code in CODES:
        base = ROOT if code == "en" else DOCS / "i18n" / code
        for name in GUIDES:
            path = DOCS / name if code == "en" and name == "testing.md" else base / name
            text = check_guide(path)
            if name == "README.md":
                require(f"# PP · v{version}\n" in text, f"{path}: guide version differs")
                check_labels(code, text)
            if name == "testing.md":
                require(f"./scripts/release-notes.sh v{version}" in text,
                        f"{path}: release example is out of date")
            if name == "THIRD_PARTY.md":
                require(runtime[1] in text, f"{path}: runtime version differs")
            if name == "CHANGELOG.md":
                require(sections(text) == expected, f"{path}: release sections differ")
    print(f"Checked {len(GUIDES)} guides and {len(expected)} releases in {len(CODES)} languages")


if __name__ == "__main__":
    main()
