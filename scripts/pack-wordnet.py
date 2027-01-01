"""Compile Open English Wordnet into PP's offline dictionary."""
from __future__ import annotations

import argparse
from collections import defaultdict
import gzip
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import tempfile
from typing import BinaryIO
import xml.etree.ElementTree as ET


SOURCE_URL = (
    "https://github.com/globalwordnet/english-wordnet/releases/download/"
    "2026-edition/english-wordnet-2026.xml.gz"
)
SOURCE_SHA256 = "4be64823834af267cb311995bcd46fca7a64f1c7d5b5f21c3fd747f78b861c5c"
PARTS_OF_SPEECH = {"n", "v", "a", "s", "r"}


def verify_source(source: BinaryIO) -> None:
    digest = hashlib.sha256()
    for block in iter(lambda: source.read(1024 * 1024), b""):
        digest.update(block)
    if digest.hexdigest() != SOURCE_SHA256:
        raise ValueError("SHA-256 mismatch for Open English Wordnet 2026")
    source.seek(0)


def single_word(text: str) -> str:
    if any(character.isspace() for character in text):
        return ""
    return text.lower()


def read_wordnet(source: gzip.GzipFile) -> dict[str, list[tuple[str, str]]]:
    entries: list[tuple[str, list[str], list[str]]] = []
    synsets: dict[str, list[tuple[str, str]]] = {}
    for _, element in ET.iterparse(source):
        if element.tag == "LexicalEntry":
            lemma = element.find("Lemma")
            if lemma is None:
                raise ValueError("Lexical entry is missing its lemma")
            word = single_word(lemma.attrib["writtenForm"])
            forms = [single_word(form.attrib["writtenForm"]) for form in element.findall("Form")]
            senses = [sense.attrib["synset"] for sense in element.findall("Sense")]
            entries.append((word, forms, senses))
            element.clear()
        elif element.tag == "Synset":
            part = element.attrib["partOfSpeech"]
            if part in PARTS_OF_SPEECH:
                definitions = [
                    "".join(definition.itertext()).strip()
                    for definition in element.findall("Definition")
                ]
                synsets[element.attrib["id"]] = [
                    (part, definition) for definition in definitions if definition
                ]
            element.clear()

    words: dict[str, list[tuple[str, str]]] = defaultdict(list)
    aliases: dict[str, list[tuple[str, str]]] = defaultdict(list)
    for word, forms, senses in entries:
        definitions = [definition for sense in senses for definition in synsets.get(sense, [])]
        if not definitions:
            continue
        if word:
            words[word].extend(definitions)
        for form in forms:
            if form and form != word:
                aliases[form].extend(definitions)

    # A headword's own senses take priority over senses from any matching inflection.
    for form, definitions in aliases.items():
        words[form].extend(definitions)
    return words


def write_index(output: Path, words: dict[str, list[tuple[str, str]]]) -> None:
    rows = []
    for word in sorted(words, key=str.encode):
        definitions = list(dict.fromkeys(words[word]))
        payload = json.dumps(definitions, ensure_ascii=False, separators=(",", ":"))
        rows.append(word.encode("utf-8") + b"\t" + payload.encode("utf-8"))

    # The count and offsets occupy one 32-bit field each. Offsets are absolute.
    offsets = [4 * (len(rows) + 2)]
    for row in rows:
        offsets.append(offsets[-1] + len(row))
    with output.open("wb") as index:
        index.write(struct.pack("<I", len(rows)))
        index.write(struct.pack(f"<{len(offsets)}I", *offsets))
        index.writelines(rows)


def pack_wordnet(output: Path, source: Path | None) -> int:
    with tempfile.TemporaryDirectory(prefix=".pack-wordnet-", dir=output.parent) as temporary:
        staging = Path(temporary)
        if source is None:
            source = staging / "english-wordnet-2026.xml.gz"
            subprocess.run(
                [
                    "curl", "--fail", "--silent", "--show-error", "--location", "--retry", "3",
                    "--connect-timeout", "10", "--max-time", "120", "--proto", "=https",
                    "--proto-redir", "=https", "--output", str(source), SOURCE_URL,
                ],
                check=True,
            )
        with source.open("rb") as compressed:
            verify_source(compressed)
            with gzip.GzipFile(fileobj=compressed) as xml:
                words = read_wordnet(xml)
        if not words:
            raise ValueError("Open English Wordnet contains no usable entries")
        staged_output = staging / "wordnet.bin"
        write_index(staged_output, words)
        staged_output.replace(output)
    return len(words)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="Path to the generated binary index")
    parser.add_argument("--source", type=Path, help="Use an existing copy of the pinned gzip file")
    args = parser.parse_args()
    try:
        count = pack_wordnet(args.output, args.source)
    except (OSError, ValueError, ET.ParseError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"{parser.prog}: {error}\n")
    print(f"Packed {count:,} Wordnet entries in {args.output}")


if __name__ == "__main__":
    main()
