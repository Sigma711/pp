#!/bin/sh
set -eu

if [ "$#" -ne 1 ]; then
    printf 'Usage: %s ENGINE_DIRECTORY\n' "$0" >&2
    exit 2
fi

exec python3 - "$1" <<'PY'
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

RUNTIME_RELEASE = "b13852"
RUNTIME = f"https://github.com/ggml-org/llama.cpp/releases/download/{RUNTIME_RELEASE}/llama-{RUNTIME_RELEASE}-bin-macos-arm64.tar.gz"
RUNTIME_SHA256 = "4c99ede323ea8b9ffcb6a87f809e2f9e343154f82f41163d0eeebd4b9b29337a"
RUNTIME_LICENSE = f"https://raw.githubusercontent.com/ggml-org/llama.cpp/{RUNTIME_RELEASE}/LICENSE"
MODEL_REPO = "Tencent-Hunyuan/Hy-MT3-1.8B-GGUF"
MODEL_NAME = "Hy-MT3-1.8B-Q4_K_M.gguf"
MODEL_BASE = f"https://modelscope.cn/models/{MODEL_REPO}/resolve/master"
MODEL = f"{MODEL_BASE}/{MODEL_NAME}"
MODEL_MIRROR = f"https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF/resolve/main/{MODEL_NAME}"
MODEL_LICENSE = "https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF/raw/main/LICENSE.txt"
MODEL_SIZE = 1_348_432_160
MODEL_SHA256 = "bae6e591103654ff43ef0de7d1492f6e6df1f955505f6bb2cc52e86fc399a942"
CHUNK_BYTES = 8 * 1024 * 1024
DOWNLOAD_WORKERS = 6


def fetch(url, output, *options):
    subprocess.run(
        ["curl", "-fLsS", "--retry", "3", "--connect-timeout", "10", "--speed-limit",
         "1024", "--speed-time", "30", "--proto", "=https", "--proto-redir", "=https",
         *options, "-o", output, url],
        check=True,
    )


def verify(path, expected):
    digest = sha256()
    with path.open("rb") as handle:
        for data in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(data)
    if digest.hexdigest() != expected:
        raise ValueError(f"SHA-256 mismatch for {path.name}")


def fetch_model(scratch, output):
    # Prefer a single transfer. Some mirrors only serve bounded ranges.
    try:
        fetch(MODEL_MIRROR, output, "--max-filesize", str(MODEL_SIZE))
        verify(output, MODEL_SHA256)
        return
    except (subprocess.CalledProcessError, ValueError):
        output.unlink(missing_ok=True)

    ranges = [(start, min(start + CHUNK_BYTES, MODEL_SIZE))
              for start in range(0, MODEL_SIZE, CHUNK_BYTES)]

    def download_part(bounds):
        start, end = bounds
        output = scratch / f"part-{start}"
        length = end - start
        options = ("--range", f"{start}-{end - 1}", "--max-filesize", str(length))
        try:
            fetch(MODEL, output, *options)
            if output.stat().st_size != length:
                raise ValueError(f"Unexpected ModelScope byte count at offset {start}")
        except (subprocess.CalledProcessError, ValueError):
            fetch(MODEL_MIRROR, output, *options)
            if output.stat().st_size != length:
                raise ValueError(f"Unexpected Hugging Face byte count at offset {start}")
        return output

    with ThreadPoolExecutor(max_workers=DOWNLOAD_WORKERS) as executor:
        parts = list(executor.map(download_part, ranges))
    with output.open("wb") as handle:
        for path in parts:
            with path.open("rb") as part:
                shutil.copyfileobj(part, handle, 1024 * 1024)
            path.unlink()
    verify(output, MODEL_SHA256)


def runtime_assets(archive, scratch, engine):
    verify(archive, RUNTIME_SHA256)
    extracted = scratch / "runtime"
    extracted.mkdir()
    subprocess.run(["/usr/bin/tar", "-xf", archive, "-C", extracted], check=True)
    completion = next(extracted.rglob("llama-completion"))
    bin_path = engine / "bin"
    bin_path.mkdir()
    shutil.copy2(completion, bin_path)
    patterns = ("libggml*.dylib", "libllama.*.dylib", "libllama.dylib",
                "libllama-common*.dylib", "libllama-completion-impl.dylib")
    for pattern in patterns:
        for library in completion.parent.glob(pattern):
            shutil.copy2(library, bin_path, follow_symlinks=False)
    subprocess.run([bin_path / "llama-completion", "--version"], check=True)


def build_engine(destination):
    destination.parent.mkdir(parents=True, exist_ok=True)
    if destination.exists():
        verify(destination / "model.gguf", MODEL_SHA256)
        subprocess.run([destination / "bin/llama-completion", "--version"], check=True)
        print(f"Verified existing engine at {destination}")
        return

    with tempfile.TemporaryDirectory(dir=destination.parent, prefix=".pp-engine-") as staging:
        scratch = Path(staging)
        engine = scratch / "Engine"
        engine.mkdir()
        license_dir = engine / "licenses"
        license_dir.mkdir()
        archive = scratch / "runtime.tar.gz"

        with ThreadPoolExecutor(max_workers=4) as executor:
            model_task = executor.submit(fetch_model, scratch, engine / "model.gguf")
            downloads = [
                executor.submit(fetch, RUNTIME, archive),
                executor.submit(fetch, RUNTIME_LICENSE, license_dir / "llama.cpp-MIT.txt"),
                executor.submit(fetch, MODEL_LICENSE, license_dir / "Hy-MT3-Apache-2.0.txt"),
            ]
            for download in downloads:
                download.result()
            if "END OF TERMS AND CONDITIONS" not in (license_dir / "Hy-MT3-Apache-2.0.txt").read_text():
                raise ValueError("Incomplete Hy-MT3 license")
            runtime_assets(archive, scratch, engine)
            model_task.result()

        (engine / "SOURCES.txt").write_text(
            f"Tencent Hy-MT3-1.8B Q4_K_M (Apache-2.0)\n{MODEL}\n{MODEL_MIRROR}\nLicense: {MODEL_LICENSE}\n"
            f"SHA-256 {MODEL_SHA256}\n\n"
            f"llama.cpp {RUNTIME_RELEASE} macOS arm64 (MIT)\n{RUNTIME}\nLicense: {RUNTIME_LICENSE}\n"
            f"SHA-256 {RUNTIME_SHA256}\n",
            encoding="utf-8",
        )
        engine.rename(destination)
    print(f"Verified engine at {destination}")


build_engine(Path(sys.argv[1]).resolve())
PY
