import gzip
import json
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]


def entry(word, language, part, *glosses, **fields):
    return dict(word=word, lang_code=language, pos=part,
                senses=[{"glosses": list(glosses)}], **fields)


def read_index(path):
    data = path.read_bytes()
    count, = struct.unpack_from("<I", data)
    offsets = struct.unpack_from(f"<{count + 1}I", data, 4)
    assert offsets[0] == 4 * (count + 2)
    assert offsets[-1] == len(data)
    entries = {}
    for start, end in zip(offsets, offsets[1:]):
        word, senses = data[start:end].decode().split("\t", 1)
        entries[word] = json.loads(senses)
    assert len(entries) == count
    assert list(entries) == sorted(entries, key=str.encode)
    return entries


class PackDictionariesTest(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.directory = scratch.name
        self.root = Path(self.directory)
        self.output = self.root / "packs"

    def compile(self, records, *options, compressed=False):
        source = self.root / ("source.jsonl.gz" if compressed else "source.jsonl")
        open_source = gzip.open if compressed else open
        with open_source(source, "wt", encoding="utf-8") as handle:
            for record in records:
                handle.write(json.dumps(record, ensure_ascii=False) + "\n")
        return subprocess.run(
            [sys.executable, ROOT / "scripts/pack-dictionaries.py", source, self.output, *options],
            check=True, capture_output=True, text=True,
        )

    def test_finnish_keeps_explicit_words_without_expanding_inflection_tables(self):
        self.compile([
            entry("talo", "fi", "noun", "house", forms=[{"form": "talossanikaan"}]),
            entry("talot", "fi", "noun", "plural of talo"),
        ])
        self.assertEqual(set(read_index(self.output / "fi.bin")), {"talo", "talot"})

    def test_plain_jsonl_writes_sorted_wordnet_compatible_indices(self):
        self.compile([
            entry("ÉCOLE", "fr", "noun", "school", "school"),
            entry("donc", "fr", "conj", "therefore"),
            entry("donc", "fr", "adv", "then"),
            entry("militar", "es", "adj", "military"),
            entry("book", "en", "noun", "a bound set of sheets"),
            entry("bad\tkey", "fr", "noun", "invalid"),
        ])
        self.assertEqual({path.name for path in self.output.glob("*.bin")}, {"fr.bin", "es.bin"})
        self.assertEqual(read_index(self.output / "fr.bin"), {
            "donc": [["conj", "therefore"], ["r", "then"]],
            "école": [["n", "school"]],
        })
        self.assertEqual(read_index(self.output / "es.bin"), {"militar": [["a", "military"]]})

    def test_gzip_maps_wiktionary_codes_to_shared_pp_files(self):
        self.compile([
            entry("显示", "zh", "verb", "to display"),
            entry("mesto", "sh", "noun", "place"),
            entry("bahay", "fil", "noun", "house"),
            entry("mal", "kmr", "noun", "home"),
            entry("hus", "no", "noun", "house"),
            entry("үй", "kk", "noun", "house"),
            entry("гэр", "mn", "noun", "home"),
            entry("livre", "fr", "noun", "book"),
        ], *(argument for lang in ("zh-TR", "sr", "hr", "tl", "ku", "nb", "kk-Cyrl", "mn-Cyrl")
             for argument in ("--language", lang)), compressed=True)
        expected = {
            "zh": "显示", "sr": "mesto", "hr": "mesto", "tl": "bahay",
            "ku": "mal", "nb": "hus", "kk": "үй", "mn": "гэр",
        }
        self.assertEqual({path.stem for path in self.output.glob("*.bin")}, expected.keys())
        for lang, word in expected.items():
            self.assertIn(word, read_index(self.output / f"{lang}.bin"))

    def test_resolves_script_forms_and_redirect_chains_with_headword_priority(self):
        self.compile([
            entry("图书馆", "zh", "noun", "library", forms=[
                {"form": "圖書館", "tags": ["Traditional-Chinese"]},
                {"form": "túshūguǎn", "tags": ["romanization"]},
            ]),
            entry("图书馆", "zh", "noun", "used as a proper name", forms=[
                {"form": "图图", "tags": ["alternative"]},
            ]),
            entry("圖書館", "zh", "noun", "a building for books"),
            entry("书", "zh", "character", redirects=["書"]),
            entry("書", "zh", "noun", "book"),
            {"title": "読む", "redirect": "読書#Japanese", "pos": "hard-redirect"},
            entry("読書", "ja", "soft-redirect", redirects=["どくしょ"]),
            entry("どくしょ", "ja", "noun", "reading books", redirects=["読書"]),
            entry("未定義", "ja", "soft-redirect", redirects=["別名"]),
            entry("別名", "ja", "soft-redirect", redirects=["未定義"]),
            {"word": "mangeons", "lang_code": "fr", "pos": "verb",
             "senses": [{"form_of": [{"word": "manger"}]}]},
            entry("manger", "fr", "verb", "to eat"),
        ])
        chinese = read_index(self.output / "zh.bin")
        self.assertEqual(chinese["圖書館"], [["n", "a building for books"], ["n", "library"]])
        self.assertEqual(chinese["图图"], [["n", "used as a proper name"]])
        self.assertEqual(chinese["书"], [["n", "book"]])
        self.assertNotIn("túshūguǎn", chinese)
        self.assertEqual(read_index(self.output / "ja.bin"), {
            "どくしょ": [["n", "reading books"]],
            "読書": [["n", "reading books"]],
            "読む": [["n", "reading books"]],
        })
        self.assertEqual(read_index(self.output / "fr.bin")["mangeons"], [["v", "to eat"]])

    def test_cantonese_pack_includes_tagged_chinese_senses(self):
        self.compile([
            {"word": "馬", "lang_code": "zh", "pos": "noun",
             "senses": [{"glosses": ["horse"]},
                        {"glosses": ["horse race"], "tags": ["Cantonese"]}],
             "forms": [{"form": "马", "tags": ["Simplified-Chinese"]}]},
            entry("靚", "yue", "adj", "pretty"),
            entry("雪", "zh", "noun", "snow"),
        ], "--language", "yue")
        self.assertEqual(read_index(self.output / "yue.bin"), {
            "靚": [["a", "pretty"]],
            "馬": [["n", "horse race"]],
            "马": [["n", "horse race"]],
        })


if __name__ == "__main__":
    unittest.main()
