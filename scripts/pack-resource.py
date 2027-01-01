"""Pack a PP model and sign its manifest offline."""

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile


ASSETS = Path(__file__).resolve().parents[1] / "assets"
PUBLIC_KEY = ASSETS / "resource-public.pem"
MAX_REVISION = 2_147_483_647
MIN_MODEL_BYTES = 1_048_576
MAX_MODEL_BYTES = 2_000_000_000
GGUF_V3_HEADER = b"GGUF\x03\x00\x00\x00"


def stage_model(source: Path, destination: Path) -> tuple[int, str]:
    digest = hashlib.sha256()
    size = 0
    with source.open("rb") as input_file, destination.open("wb") as output_file:
        header = input_file.read(len(GGUF_V3_HEADER))
        if header != GGUF_V3_HEADER:
            raise ValueError("The model must have a little-endian GGUF v3 header")
        input_file.seek(0)

        for block in iter(lambda: input_file.read(1_048_576), b""):
            size += len(block)
            if size > MAX_MODEL_BYTES:
                raise ValueError(f"The model exceeds the {MAX_MODEL_BYTES:,}-byte limit")
            digest.update(block)
            output_file.write(block)

    if size < MIN_MODEL_BYTES:
        raise ValueError(f"The model must be at least {MIN_MODEL_BYTES:,} bytes")
    return size, digest.hexdigest()


def sign_payload(payload: str, private_key: Path, staging: Path) -> str:
    signed_bytes = staging / "signed-payload"
    signature = staging / "signature"
    signed_bytes.write_bytes(payload.encode("utf-8"))
    command = ["openssl", "dgst", "-sha256", "-sigopt", "rsa_padding_mode:pkcs1"]
    subprocess.run(
        [
            *command, "-keyform", "PEM", "-sign", str(private_key),
            "-out", str(signature), str(signed_bytes),
        ],
        check=True,
    )
    try:
        subprocess.run(
            [
                *command, "-keyform", "PEM", "-verify", str(PUBLIC_KEY),
                "-signature", str(signature), str(signed_bytes),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
        )
    except subprocess.CalledProcessError as error:
        raise ValueError("Signature verification failed against assets/resource-public.pem") from error
    return signature.read_bytes().hex()


def pack_model(revision: int, source: Path, private_key: Path, output: Path) -> None:
    if not 1 <= revision <= MAX_REVISION:
        raise ValueError(f"Revision must be between 1 and {MAX_REVISION}")
    if not source.is_file():
        raise ValueError(f"Input must be a regular file: {source}")
    size = source.stat().st_size
    if not MIN_MODEL_BYTES <= size <= MAX_MODEL_BYTES:
        raise ValueError(f"The model must contain {MIN_MODEL_BYTES:,} to {MAX_MODEL_BYTES:,} bytes")
    if output.exists():
        raise ValueError(f"Output directory already exists: {output}")
    if private_key.resolve().is_relative_to(ASSETS.parent) or not private_key.is_file():
        raise ValueError("Provide a private signing key file outside this checkout")
    if not PUBLIC_KEY.is_file():
        raise ValueError("Missing assets/resource-public.pem")

    with tempfile.TemporaryDirectory(prefix=".pack-resource-", dir=output.parent) as temporary:
        staging = Path(temporary)
        asset = staging / f"model-{revision}.gguf"
        size, digest = stage_model(source, asset)
        payload = json.dumps(
            {"kind": "model", "revision": revision, "size": size, "sha256": digest},
            separators=(",", ":"),
        )
        signature = sign_payload(payload, private_key, staging)
        manifest = staging / "model.json"
        manifest.write_text(
            json.dumps({"payload": payload, "signature": signature}, separators=(",", ":")) + "\n",
            encoding="utf-8",
        )

        output.mkdir()
        try:
            asset.replace(output / asset.name)
            manifest.replace(output / manifest.name)
        except OSError:
            (output / asset.name).unlink(missing_ok=True)
            output.rmdir()
            raise


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("revision", type=int)
    parser.add_argument("input", type=Path)
    parser.add_argument("--signing-key", required=True, type=Path, help="External RSA private PEM")
    parser.add_argument("--output-dir", required=True, type=Path, help="New directory for the release assets")
    args = parser.parse_args()
    try:
        pack_model(args.revision, args.input, args.signing_key, args.output_dir)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"{parser.prog}: {error}\n")
    print(f"Packed and verified model revision {args.revision} in {args.output_dir}")


if __name__ == "__main__":
    main()
