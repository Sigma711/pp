"""Exercise the split between embedded and optional dictionary data."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


class DictionaryBundle(unittest.TestCase):
    def test_only_optional_dictionaries_appear_in_pinned_download_list(self):
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            inputs, app, downloads = work / "inputs", work / "app", work / "downloads"
            inputs.mkdir()
            codes = {row.split()[0].split("-")[0] for row in
                     (ROOT / "assets/languages.tsv").read_text().splitlines()} - {"en"}
            for code in codes:
                (inputs / f"{code}.bin").write_bytes(code.encode() * 10)
            cmd = [sys.executable, ROOT / "scripts/stage-dictionaries.py", inputs, app, downloads]
            subprocess.run(cmd, check=True)
            self.assertEqual({p.stem for p in app.glob("*.bin")}, set("zh es fr pt ru ja ko".split()))
            index = json.loads((app / "catalog.json").read_text())
            self.assertEqual(len(index), 91)
            for code, entry in index.items():
                data = (downloads / f"pp-{code}.bin").read_bytes()
                self.assertEqual(entry, {"size": len(data), "sha256": hashlib.sha256(data).hexdigest()})
            (inputs / "zh.bin").unlink()
            self.assertNotEqual(subprocess.run(cmd, capture_output=True).returncode, 0)


if __name__ == "__main__":
    unittest.main()
