#!/usr/bin/env python3
"""Package and build/test sealed archives locally; never contact a registry."""
from pathlib import Path
import os
import shutil
import subprocess
import tarfile
import tempfile
import tomllib

root = Path(__file__).resolve().parents[1]
subprocess.run(["cargo", "package", "--workspace", "--no-verify", "--allow-dirty", "--offline"], cwd=root, check=True)
version = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["package"]["version"]
names = ["rustfmt-next-config", "rustfmt-next-parser", "rustfmt-next-core", "rustfmt-next"]
with tempfile.TemporaryDirectory(prefix="rustfmt-next-packages-") as temporary:
    directory = Path(temporary)
    members = []
    patches = []
    for name in names:
        archive = root / "target/package" / f"{name}-{version}.crate"
        with tarfile.open(archive) as package:
            package.extractall(directory, filter="data")
        member = f"{name}-{version}"
        members.append(f'"{member}"')
        patches.append(f'{name} = {{ path = "{member}" }}')
    (directory / "Cargo.toml").write_text('[workspace]\nresolver = "3"\nmembers = [' + ",".join(members) + ']\n[patch.crates-io]\n' + "\n".join(patches) + "\n")
    shutil.copyfile(root / "Cargo.lock", directory / "Cargo.lock")
    # Cargo tarballs normalize mtimes. A shared target directory can then reuse
    # stale test executables; fresh mtimes and a fresh target force exact verification.
    for path in directory.rglob("*"):
        if path.is_file():
            os.utime(path, None)
    environment = dict(os.environ, CARGO_TARGET_DIR=str(directory / "target"))
    for command in [["cargo", "build", "--workspace", "--locked", "--offline"], ["cargo", "test", "--workspace", "--locked", "--offline"]]:
        subprocess.run(command, cwd=directory, env=environment, check=True)
print("All four sealed local archives build and pass their tests. Nothing was published.")
