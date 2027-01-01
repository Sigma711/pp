"""Stage the default dictionaries and pin downloads in the signed app resources."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil

ROOT = Path(__file__).resolve().parents[1]
DEFAULTS = {"zh", "es", "fr", "pt", "ru", "ja", "ko"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("embedded", type=Path)
    parser.add_argument("downloads", type=Path)
    args = parser.parse_args()
    codes = {line.split()[0].split("-")[0] for line in
             (ROOT / "assets/languages.tsv").read_text(encoding="utf-8").splitlines()}
    codes.remove("en")  # English is shipped separately as Open English Wordnet.
    args.embedded.mkdir(parents=True, exist_ok=True)
    args.downloads.mkdir(parents=True, exist_ok=True)
    catalog = {}
    for code in sorted(codes):
        path = args.source / f"{code}.bin"
        if not path.is_file() or not 8 < path.stat().st_size <= 1_000_000_000:
            parser.error(f"Missing or invalid dictionary: {code}")
        if code in DEFAULTS:
            shutil.copyfile(path, args.embedded / path.name)
        else:
            digest = hashlib.sha256()
            with path.open("rb") as stream:
                for block in iter(lambda: stream.read(1024 * 1024), b""):
                    digest.update(block)
            catalog[code] = {"size": path.stat().st_size, "sha256": digest.hexdigest()}
            shutil.copyfile(path, args.downloads / f"pp-{code}.bin")
    (args.embedded / "catalog.json").write_text(json.dumps(catalog, indent=2) + "\n")


if __name__ == "__main__":
    main()
