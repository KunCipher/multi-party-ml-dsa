#!/usr/bin/env python3
"""Prepare the two patched crates outside the working tree. Requires Python 3.9+."""
import argparse
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile

ROOT = Path(__file__).resolve().parents[1]
PATCHES = ROOT / "patches"
CARGO = Path(os.environ.get("CARGO_HOME", "~/.cargo")).expanduser().resolve()
CACHE = CARGO / "kuncipher" / "multi-party-ml-dsa"
PACKAGES = {
    "threshold-ml-dsa": ("0.5.1", "42ce67c2c040e41727eb17b72e7324e11b0cf9001f23a3cbc148f9633ebe3c2b"),
    "confium-tc-ml-dsa": ("0.10.22", "d9384ebe080f40addc6ce943466e038963240a846a18deb71e7ed59f565af534"),
}


def archive(name, version, checksum, offline):
    filename = f"{name}-{version}.crate"
    cached = CACHE / filename
    for path in [cached, *(CARGO / "registry/cache").glob("*/" + filename)]:
        if path.is_file() and hashlib.sha256(path.read_bytes()).hexdigest() == checksum:
            return path
    if offline:
        raise SystemExit(f"Missing verified archive for {filename} in offline mode")
    with tempfile.TemporaryDirectory(dir=CACHE) as tmp:
        path = Path(tmp) / filename
        subprocess.run(["curl", "-q", "--fail", "--silent", "--show-error", "--retry", "2",
                        "--max-time", "90", "--output", path,
                        f"https://static.crates.io/crates/{name}/{filename}"], check=True)
        if hashlib.sha256(path.read_bytes()).hexdigest() != checksum:
            raise SystemExit(f"SHA-256 mismatch for {filename}")
        path.replace(cached)
    return cached


def prepare(directory, name, version, checksum, offline):
    package = f"{name}-{version}"
    source = directory / name
    source.mkdir()
    with tarfile.open(archive(name, version, checksum, offline), "r:gz") as tar:
        for item in tar:
            if item.isdir():
                continue
            rel = Path(item.name).relative_to(package)
            if not item.isfile() or ".." in rel.parts:
                raise ValueError(f"Unexpected archive entry: {item.name}")
            dest = source / rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            with tar.extractfile(item) as src, dest.open("xb") as dst:
                shutil.copyfileobj(src, dst)
    subprocess.run(["git", "apply", "--unidiff-zero", PATCHES / (package + ".patch")],
                   cwd=source, check=True)
    if name == "confium-tc-ml-dsa":
        ipc = source / "src/talus/ipc.rs"
        ipc.parent.mkdir(exist_ok=True)
        shutil.copyfile(PATCHES / "ipc.rs", ipc)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true", help="use cached archives only")
    args = parser.parse_args()
    offline = args.offline or os.environ.get("CARGO_NET_OFFLINE") == "true"
    if ROOT in CACHE.parents or CACHE == ROOT:
        raise SystemExit("Set CARGO_HOME outside the repository")
    CACHE.mkdir(parents=True, exist_ok=True)
    digest = hashlib.sha256(Path(__file__).read_bytes())
    for item in sorted(PATCHES.iterdir()):
        if item.suffix in (".patch", ".rs"):
            digest.update(item.name.encode())
            digest.update(item.read_bytes())
    dest = CACHE / digest.hexdigest()
    link = ROOT / ".deps"
    if not dest.exists():
        with tempfile.TemporaryDirectory(dir=CACHE) as tmp:
            stage = Path(tmp) / "src"
            stage.mkdir()
            for name, (version, checksum) in PACKAGES.items():
                prepare(stage, name, version, checksum, offline)
            try:
                stage.rename(dest)
            except OSError:
                if not dest.is_dir():
                    raise
    if link.is_symlink() and link.resolve() == dest:
        return
    if link.exists() and not link.is_symlink():
        raise SystemExit(f"Refusing to replace {link}")
    with tempfile.TemporaryDirectory(dir=ROOT) as tmp:
        pending = Path(tmp) / "deps"
        pending.symlink_to(dest, target_is_directory=True)
        pending.replace(link)
    print(f"Prepared dependencies in {dest}")


if __name__ == "__main__":
    main()
