"""Compile an English Wiktionary Wiktextract JSONL dump into PP dictionaries."""
from __future__ import annotations

import argparse
from contextlib import closing
import gzip
from itertools import groupby
import json
from pathlib import Path
import shutil
import sqlite3
import struct
import sys
import tempfile

try:
    from orjson import loads  # pyright: ignore[reportMissingImports]
except ImportError:
    from json import loads


LANGUAGES_PATH = Path(__file__).resolve().parents[1] / "assets/languages.tsv"
SHARED_LANGUAGES = {"zh-TR": "zh", "kk-Cyrl": "kk", "mn-Cyrl": "mn"}
WIKTIONARY_LANGUAGES = {
    "sh": ("sr", "hr"),
    "fil": ("tl",),
    "kmr": ("ku",),
    "no": ("nb",),
}
PARTS_OF_SPEECH = {"noun": "n", "verb": "v", "adj": "a", "adv": "r", "name": "proper-noun"}
MAX_KEY_BYTES = 256
MAX_ROW_BYTES = 128 * 1024
BATCH_SIZE = 20_000
IGNORED_FORM_TAGS = {"romanization", "table-tags", "inflection-template"}


def language_codes() -> set[str]:
    return {
        line.split("\t", 1)[0] for line in LANGUAGES_PATH.read_text(encoding="utf-8").splitlines()
    } - {"en"}


def lookup_key(value: str) -> str:
    key = value.strip().lower()
    if len(key.encode("utf-8")) > MAX_KEY_BYTES or any(c.isspace() or c == "\0" for c in key):
        return ""
    return key


def ingest(db: sqlite3.Connection, source: Path, languages: set[str]) -> int:
    db.execute("CREATE TABLE entries (lang TEXT, word TEXT, part TEXT, gloss TEXT, record INTEGER)")
    db.execute("CREATE TABLE aliases (lang TEXT, word TEXT, target TEXT, redirect INTEGER, record INTEGER)")
    entries: list[tuple[str, str, str, str, int]] = []
    aliases: list[tuple[str, str, str, int, int | None]] = []
    open_source = gzip.open if source.suffix == ".gz" else open
    by_code = {lang: (lang,) for lang in languages}
    by_code.update({code: tuple(lang for lang in destinations if lang in languages)
                    for code, destinations in WIKTIONARY_LANGUAGES.items()})
    line_number = 0
    with open_source(source, "rb") as handle:
        for line_number, line in enumerate(handle, 1):
            if not line[:1].strip() and not line.strip():
                continue
            try:
                record = loads(line)
            except ValueError as error:
                raise ValueError(f"{source}:{line_number}: {error}") from error
            if not isinstance(record, dict):
                raise ValueError(f"{source}:{line_number}: expected a JSON object")
            if record.get("pos") == "hard-redirect":
                word = lookup_key(record.get("title", record.get("word", "")))
                target = lookup_key(record.get("redirect", "").split("#", 1)[0])
                if word and target and word != target:
                    aliases.append(("", word, target, 1, None))
                    if len(aliases) >= BATCH_SIZE:
                        db.executemany("INSERT INTO aliases VALUES (?, ?, ?, ?, ?)", aliases)
                        aliases.clear()
                continue
            code = record.get("lang_code", "")
            senses = record.get("senses", ())
            batches = [(lang, senses) for lang in by_code.get(code, ())]
            if code == "zh" and "yue" in languages:
                cantonese = [sense for sense in senses if "Cantonese" in sense.get("tags", ())]
                if cantonese:
                    batches.append(("yue", cantonese))
            if not batches:
                continue
            word = lookup_key(record.get("word", ""))
            part = record.get("pos", "")
            if not word or not isinstance(part, str) or not part:
                continue
            part = PARTS_OF_SPEECH.get(part, part)
            # Generated Finnish paradigms alone add 1.9 GB. Keep explicit entries and links.
            forms = set() if code == "fi" else {
                lookup_key(form.get("form", "")) for form in record.get("forms", ())
                if IGNORED_FORM_TAGS.isdisjoint(form.get("tags", ()))
            } - {"", "-", "—", word}
            redirects = {lookup_key(link.split("#", 1)[0]) for link in record.get("redirects", ())}
            for lang, selected_senses in batches:
                links = {
                    link.get("word", "") for sense in (record, *selected_senses)
                    for field in ("alt_of", "form_of") for link in sense.get(field, ())
                }
                targets = {lookup_key(link.split("#", 1)[0]) for link in links} - {"", word}
                glosses = [value for sense in selected_senses for gloss in sense.get("glosses", ())
                           if (value := gloss.strip())]
                if glosses:
                    aliases.extend((lang, alias, word, 0, line_number) for alias in forms)
                    entries.extend((lang, word, part, gloss, line_number) for gloss in glosses)
                aliases.extend((lang, word, target, 0, None) for target in targets - redirects)
                aliases.extend((lang, word, target, 1, None) for target in redirects - {"", word})
            if len(entries) >= BATCH_SIZE:
                db.executemany("INSERT INTO entries VALUES (?, ?, ?, ?, ?)", entries)
                entries.clear()
            if len(aliases) >= BATCH_SIZE:
                db.executemany("INSERT INTO aliases VALUES (?, ?, ?, ?, ?)", aliases)
                aliases.clear()
    db.executemany("INSERT INTO entries VALUES (?, ?, ?, ?, ?)", entries)
    db.executemany("INSERT INTO aliases VALUES (?, ?, ?, ?, ?)", aliases)
    db.execute("CREATE INDEX entry_lookup ON entries (lang, word, record)")
    db.execute("CREATE INDEX alias_lookup ON aliases (lang, target, redirect)")
    db.commit()
    return line_number


def write_index(db: sqlite3.Connection, lang: str, output: Path) -> int:
    # Walk only hard and soft redirects recursively. Inflections and variant
    # spellings can converge on common words and are indexed as a single hop.
    # CROSS JOIN keeps these lookups driven by the aliases, then the entry index.
    rows = db.execute(
        """
        WITH RECURSIVE reachable(word, target) AS (
            SELECT aliases.word, aliases.target FROM aliases
            WHERE aliases.redirect AND aliases.lang IN (:lang, '') AND EXISTS (
                SELECT 1 FROM entries WHERE entries.lang = :lang AND entries.word = aliases.target
            )
            UNION
            SELECT aliases.word, reachable.target FROM reachable CROSS JOIN aliases
              ON aliases.target = reachable.word AND aliases.lang IN (:lang, '') AND aliases.redirect
        )
        SELECT word, part, gloss FROM (
            SELECT word, part, gloss, 0 AS priority, rowid AS source FROM entries WHERE lang = :lang
            UNION ALL
            SELECT aliases.word, entries.part, entries.gloss, 1, entries.rowid
            FROM aliases CROSS JOIN entries ON entries.lang = :lang AND entries.word = aliases.target
            WHERE aliases.lang = :lang AND NOT aliases.redirect
              AND (aliases.record IS NULL OR entries.record = aliases.record)
            UNION ALL
            SELECT reachable.word, entries.part, entries.gloss, 1, entries.rowid
            FROM reachable CROSS JOIN entries ON entries.lang = :lang AND entries.word = reachable.target
            WHERE reachable.word != reachable.target
        ) ORDER BY word, priority, source
        """,
        {"lang": lang},
    )
    count = 0
    payload_size = 0
    with tempfile.TemporaryFile(dir=output.parent) as payload, output.open("w+b") as index:
        index.write(b"\0" * 8)
        for word, senses in groupby(rows, key=lambda row: row[0]):
            key = word.encode("utf-8")
            definitions = []
            seen = set()
            size = len(key) + 3  # Tab and array brackets.
            for _, part, gloss in senses:
                if (part, gloss) in seen:
                    continue
                definition = json.dumps((part, gloss), ensure_ascii=False, separators=(",", ":")).encode()
                next_size = size + len(definition) + bool(definitions)
                if next_size > MAX_ROW_BYTES:
                    continue
                seen.add((part, gloss))
                definitions.append(definition)
                size = next_size
            if not definitions:
                continue
            payload.write(key + b"\t[" + b",".join(definitions) + b"]")
            payload_size += size
            count += 1
            if 4 * (count + 2) + payload_size >= 2**32:
                raise ValueError(f"{lang} dictionary exceeds the 32-bit offset limit")
            index.write(struct.pack("<I", payload_size))

        header_size = 4 * (count + 2)
        index.seek(0)
        index.write(struct.pack("<II", count, header_size))
        # Rewrite the relative offsets in batches after the number of rows is known.
        for offset in range(8, header_size, 64 * 1024):
            index.seek(offset)
            block = index.read(min(header_size - offset, 64 * 1024))
            offsets = [value + header_size for (value,) in struct.iter_unpack("<I", block)]
            index.seek(offset)
            index.write(struct.pack(f"<{len(offsets)}I", *offsets))
        payload.seek(0)
        shutil.copyfileobj(payload, index, length=1024 * 1024)
    return count


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="Raw English Wiktionary .jsonl or .jsonl.gz")
    parser.add_argument("output", type=Path, help="Directory for the language .bin files")
    parser.add_argument("--language", action="append", help="Compile only this PP language (repeatable)")
    parser.add_argument("--work-dir", type=Path, help="Directory for the temporary SQLite database")
    args = parser.parse_args()
    supported = language_codes()
    languages = set(args.language) if args.language else supported
    if languages - supported:
        parser.error("unsupported language codes: " + ", ".join(sorted(languages - supported)))
    languages = {SHARED_LANGUAGES.get(lang, lang) for lang in languages}
    try:
        args.output.mkdir(parents=True, exist_ok=True)
        with (
            tempfile.TemporaryDirectory(prefix="pp-dictionaries-db-", dir=args.work_dir) as work,
            tempfile.TemporaryDirectory(prefix=".pp-dictionaries-", dir=args.output) as stage,
            closing(sqlite3.connect(Path(work) / "entries.sqlite")) as db,
        ):
            # This database is scratch space, and each run rebuilds it from the dump.
            db.execute("PRAGMA journal_mode = OFF")
            db.execute("PRAGMA synchronous = OFF")
            db.execute("PRAGMA temp_store = FILE")
            db.execute("PRAGMA cache_size = -65536")
            lines = ingest(db, args.source, languages)
            print(f"Read {lines:,} JSONL lines", file=sys.stderr)

            staged = []
            missing = []
            for lang in sorted(languages):
                path = Path(stage) / f"{lang}.bin"
                count = write_index(db, lang, path)
                if count:
                    staged.append(path)
                    print(f"{lang}\t{count:,} entries\t{path.stat().st_size:,} bytes", file=sys.stderr)
                else:
                    missing.append(lang)
            if missing:
                print("Languages without entries: " + ", ".join(missing), file=sys.stderr)
            if not staged:
                raise ValueError("no usable dictionary entries for the requested languages")
            for path in staged:
                path.replace(args.output / path.name)
    except (OSError, EOFError, ValueError, sqlite3.Error) as error:
        parser.exit(1, f"{parser.prog}: {error}\n")


if __name__ == "__main__":
    main()
