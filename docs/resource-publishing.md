# Publish a PP model update

Starting with PP 0.1.4, the app looks for the signed `model.json` asset on the `pp-data-v1` GitHub prerelease. The manifest identifies a versioned GGUF file, so you can publish a model without releasing a new DMG.

## Pack and sign locally

Use Python 3.9+, OpenSSL, and the external RSA private PEM that matches [PP's public verification key](../assets/resource-public.pem). Never commit a private key or upload it as a release asset.

Pick a revision greater than the model revisions already published. Revisions are integers from 1 through 2,147,483,647. Use a Hy-MT3-1.8B GGUF compatible with PP's bundled llama.cpp runtime and translation prompt. The packer checks the GGUF v3 header and the file size (1 MiB through 2,000,000,000 bytes). Verify that the model translates successfully with PP before publishing.

Run from the checkout root. This example packs revision 12 into a new directory.

```sh
python3 scripts/pack-resource.py 12 /path/to/Hy-MT3-1.8B-Q4_K_M.gguf \
  --signing-key /path/outside/the/checkout/resource-signing.pem \
  --output-dir /tmp/pp-model-12
```

The directory contains `model-12.gguf` and `model.json` after signature verification succeeds. The manifest's `payload` string contains JSON with the fields `kind` (`model`), `revision`, `size` in bytes, and `sha256` as lowercase hex. The `signature` field holds the lowercase hex encoding of the RSA PKCS#1 v1.5 SHA-256 signature over the exact UTF-8 bytes of that string. Upload the generated manifest as-is.

## Upload to GitHub

Create a draft prerelease the first time. Keep `pp-data-v1` as a prerelease and leave the Latest designation for app releases.

```sh
gh release create pp-data-v1 --repo Sigma711/pp --draft --prerelease --latest=false \
  --title "PP model updates" --notes "Versioned model assets for PP."
```

Upload the GGUF first so the signed manifest always points to an uploaded file. Replace only `model.json` when you publish a newer revision. Keep the versioned GGUF assets already published so clients with an earlier manifest can finish their downloads.

```sh
gh release upload pp-data-v1 /tmp/pp-model-12/model-12.gguf --repo Sigma711/pp
gh release upload pp-data-v1 /tmp/pp-model-12/model.json --repo Sigma711/pp --clobber
```

For the first release, publish the draft after both uploads succeed. Run the last command after each publish to check that the release remains a prerelease and lists both assets.

```sh
gh release edit pp-data-v1 --repo Sigma711/pp --draft=false --prerelease --latest=false
gh release view pp-data-v1 --repo Sigma711/pp --json tagName,isDraft,isPrerelease,assets
```

## Build the offline dictionaries

The app includes English Wordnet and seven Wiktionary dictionaries (Chinese, Spanish, French, Portuguese, Russian, Japanese and Korean). The other 91 files are optional. Script variants can share a file. Word coverage varies by language. Finnish keeps explicit entries and redirects without expanding generated inflection tables.

A clean build downloads the [English Wiktionary extract](https://kaikki.org/dictionary/rawdata.html) and prints its SHA-256 digest. Allow several gigabytes for the compressed download and additional workspace for SQLite, sorting and output. This is build-time work. PP users never need the raw extract.

To reuse a snapshot, set `PP_WIKTIONARY_DUMP` to a local JSONL or gzipped JSONL file. For repeated builds, compile it once with Python 3.11 or later and reuse the complete directory.

```sh
python3 scripts/pack-dictionaries.py "$PP_WIKTIONARY_DUMP" /tmp/pp-dictionaries
PP_DICTIONARY_DIR=/tmp/pp-dictionaries make build
```

Build into an empty dictionary directory for each snapshot. The release workflow uploads the files in `dist/dictionary-downloads` to the matching `pp-dictionaries-vX.Y.Z` prerelease before publishing PP. Keep each set intact. The signed application includes the size and SHA-256 digest of every optional file in `Engine/dictionaries/catalog.json`. Changing a file after release will cause clients to reject it. Include the [data notice](../assets/Wiktionary-notice.txt) with redistributions.
