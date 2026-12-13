#!/usr/bin/env python3
"""Validate release versions, archive contents, and checksums without publishing."""

import argparse
import base64
import csv
import hashlib
import io
import json
import re
import stat
import subprocess
import tarfile
import tomllib
import zipfile
from email.parser import BytesParser
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[1]
RELEASE_RUST = "1.97.1"
RUST_NOTICE_SHA256 = "0a65bb747c49c7bb816cbc7188319bd6e4e8d08091c1190b8a3c0971c47968ed"
LICENSES = ("LICENSE-MIT", "LICENSE-APACHE", "LICENSE-UNICODE")
ADAPTERS = ("python", "javascript")


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def verify_versions(root: Path = ROOT) -> str:
    cargo = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
    version = cargo["package"]["version"]
    require(
        bool(re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version)),
        "Expected a stable release version",
    )
    for name in ADAPTERS:
        adapter = root / "bindings" / name
        manifest = tomllib.loads((adapter / "Cargo.toml").read_text(encoding="utf-8"))
        require(
            manifest["package"]["version"] == version,
            f"{name} version differs from Core",
        )
        require(
            manifest["dependencies"]["numresolve"]["version"] == version,
            f"{name} Core constraint differs",
        )
        lock = tomllib.loads((adapter / "Cargo.lock").read_text(encoding="utf-8"))
        for package in (manifest["package"]["name"], "numresolve"):
            require(
                any(
                    p["name"] == package
                    and p["version"] == version
                    and "source" not in p
                    for p in lock["package"]
                ),
                f"{name} lockfile differs for {package}",
            )
    lock = tomllib.loads((root / "Cargo.lock").read_text(encoding="utf-8"))
    require(
        any(
            p["name"] == "numresolve" and p["version"] == version and "source" not in p
            for p in lock["package"]
        ),
        "Core lockfile differs",
    )
    python = tomllib.loads((root / "pyproject.toml").read_text(encoding="utf-8"))[
        "project"
    ]
    require(
        python["name"] == "numresolve" and python["version"] == version,
        "Python distribution version differs",
    )
    js = root / "bindings/javascript"
    package = json.loads((js / "package.json").read_text(encoding="utf-8"))
    require(
        package["name"] == "numresolve" and package["version"] == version,
        "npm distribution version differs",
    )
    lock = json.loads((js / "package-lock.json").read_text(encoding="utf-8"))
    require(
        lock["version"] == version and lock["packages"][""]["version"] == version,
        "npm lockfile version differs",
    )
    require(
        hashlib.sha256((root / "licenses/RUST-STDLIB.html").read_bytes()).hexdigest()
        == RUST_NOTICE_SHA256,
        "Rust standard library notice differs",
    )
    return version


def validate_path(name: str) -> None:
    p = PurePosixPath(name)
    require(
        name == p.as_posix()
        and all(ord(c) >= 32 and ord(c) != 127 for c in name)
        and ":" not in name
        and name != ".",
        f"Noncanonical archive path: {name}",
    )
    require(
        not p.is_absolute() and ".." not in p.parts and "\\" not in name,
        f"Unsafe archive path: {name}",
    )
    require(
        not (
            set(p.parts)
            & {
                ".git",
                ".env",
                ".venv",
                ".superpowers",
                "superpowers",
                "node_modules",
                "target",
                "__pycache__",
                ".DS_Store",
            }
        ),
        f"Private or build path: {name}",
    )


def read_archive(path: Path) -> dict[str, bytes]:
    entries: dict[str, bytes] = {}
    if path.suffix == ".whl":
        with zipfile.ZipFile(path) as archive:
            for entry in archive.infolist():
                validate_path(
                    entry.filename.rstrip("/") if entry.is_dir() else entry.filename
                )
                if entry.is_dir():
                    continue
                require(
                    entry.filename not in entries,
                    f"Duplicate archive entry: {entry.filename}",
                )
                mode = entry.external_attr >> 16
                require(
                    stat.S_IFMT(mode) in (0, stat.S_IFREG),
                    f"Unexpected non-file archive entry: {entry.filename}",
                )
                entries[entry.filename] = archive.read(entry)
    else:
        with tarfile.open(path, "r:gz") as archive:
            for entry in archive.getmembers():
                validate_path(entry.name)
                if entry.isdir():
                    continue
                require(
                    entry.isfile(), f"Unexpected non-file archive entry: {entry.name}"
                )
                require(
                    entry.name not in entries, f"Duplicate archive entry: {entry.name}"
                )
                file = archive.extractfile(entry)
                require(file is not None, f"Unreadable archive entry: {entry.name}")
                entries[entry.name] = file.read()
    return entries


def same(entries: dict[str, bytes], key: str, source: Path) -> None:
    require(key in entries, f"Missing {key}")
    require(entries[key] == source.read_bytes(), f"Contents differ: {key}")


def tracked_sources(root: Path, *directories: str) -> list[str]:
    output = subprocess.check_output(
        ["git", "ls-files", "-z", "--", *directories], cwd=root
    )
    paths = output.decode("utf-8").split("\0")
    return sorted(path for path in paths if path)


def verify_source_members(
    entries: dict[str, bytes], expected: dict[str, Path], generated: set[str]
) -> None:
    expected_names = set(expected) | generated
    require(
        set(entries) == expected_names,
        f"Source archive members differ: missing {sorted(expected_names - set(entries))}, extra {sorted(set(entries) - expected_names)}",
    )
    for name, source in expected.items():
        same(entries, name, source)


def verify_wheel_record(entries: dict[str, bytes], record: str) -> None:
    require(record in entries, "Missing wheel RECORD")
    seen: set[str] = set()
    rows = csv.reader(
        io.StringIO(entries[record].decode("utf-8"), newline=""), strict=True
    )
    for row in rows:
        require(len(row) == 3, "Invalid wheel RECORD row")
        name, digest, size = row
        require(
            name in entries and name not in seen,
            f"Unknown or duplicate wheel RECORD path: {name}",
        )
        seen.add(name)
        if name == record:
            require(not digest and not size, "Wheel RECORD must not hash itself")
            continue
        data = entries[name]
        actual = (
            base64.urlsafe_b64encode(hashlib.sha256(data).digest())
            .rstrip(b"=")
            .decode("ascii")
        )
        require(digest == f"sha256={actual}", f"Wheel RECORD hash differs: {name}")
        require(size == str(len(data)), f"Wheel RECORD size differs: {name}")
    require(seen == set(entries), "Wheel RECORD does not cover all files")


def verify_core_sources(
    entries: dict[str, bytes], base: str, root: Path, *, sdist: bool
) -> None:
    files = [
        *tracked_sources(root, "src", "benches", "tests"),
        "Cargo.lock",
        "README.md",
        *LICENSES,
    ]
    generated: set[str]
    if sdist:
        files += [
            "Cargo.toml",
            "pyproject.toml",
            "bindings/python/Cargo.toml",
            "bindings/python/Cargo.lock",
            "bindings/python/THIRD-PARTY-NOTICES.txt",
            "licenses/RUST-STDLIB.html",
            *tracked_sources(
                root,
                "bindings/python/src",
                "bindings/python/python",
                "bindings/python/tests",
            ),
        ]
        generated = {f"{base}/PKG-INFO"}
    else:
        generated = {f"{base}/Cargo.toml", f"{base}/.cargo_vcs_info.json"}
    expected = {f"{base}/{name}": root / name for name in files}
    if not sdist:
        expected[f"{base}/Cargo.toml.orig"] = root / "Cargo.toml"
    verify_source_members(entries, expected, generated)


def verify_archive(path: Path, version: str, root: Path = ROOT) -> str:
    entries = read_archive(path)
    base = f"numresolve-{version}"
    if path.name == f"{base}.crate":
        manifest = tomllib.loads(entries[f"{base}/Cargo.toml"].decode())
        require(
            manifest["package"]["name"] == "numresolve"
            and manifest["package"]["version"] == version,
            "Core archive metadata differs",
        )
        verify_core_sources(entries, base, root, sdist=False)
        return "crate"

    if path.name == f"{base}.tar.gz":
        project = tomllib.loads(entries[f"{base}/pyproject.toml"].decode())["project"]
        require(
            project["name"] == "numresolve" and project["version"] == version,
            "sdist metadata differs",
        )
        verify_core_sources(entries, base, root, sdist=True)
        return "sdist"

    if path.name.endswith(".whl"):
        require(
            path.name.startswith(f"{base}-cp311-abi3-"),
            f"Unexpected wheel name or ABI: {path.name}",
        )
        info = f"{base}.dist-info"
        verify_wheel_record(entries, f"{info}/RECORD")
        metadata = BytesParser().parsebytes(entries[f"{info}/METADATA"])
        wheel = BytesParser().parsebytes(entries[f"{info}/WHEEL"])
        require(
            metadata["Name"] == "numresolve" and metadata["Version"] == version,
            "Wheel metadata differs",
        )
        require(
            metadata["Requires-Python"] == ">=3.11"
            and not metadata.get_all("Requires-Dist"),
            "Wheel dependency or Python requirement differs",
        )
        require(
            all(tag.startswith("cp311-abi3-") for tag in wheel.get_all("Tag", []))
            and bool(wheel.get_all("Tag")),
            "Unexpected wheel ABI",
        )
        for name in (
            *LICENSES,
            "bindings/python/THIRD-PARTY-NOTICES.txt",
            "licenses/RUST-STDLIB.html",
        ):
            same(entries, f"{info}/licenses/{name}", root / name)
        for name in tracked_sources(root, "bindings/python/python"):
            relative = name.removeprefix("bindings/python/python/")
            require(relative in entries, f"Missing wheel member: {relative}")
            # Windows checkouts can use CRLF; RECORD still checks the exact packaged bytes.
            require(
                entries[relative].replace(b"\r\n", b"\n")
                == (root / name).read_bytes().replace(b"\r\n", b"\n"),
                f"Python wrapper differs from source: {relative}",
            )
        require(
            any(
                name.startswith("numresolve/_native.")
                and name.endswith((".so", ".pyd"))
                for name in entries
            ),
            "Missing native extension",
        )
        platform = path.name.removesuffix(".whl").split("-")[-1]
        targets = {
            "manylinux_2_28_x86_64": "wheel-manylinux",
            "macosx_11_0_arm64": "wheel-macosx",
            "win_amd64": "wheel-win",
        }
        require(platform in targets, f"Unexpected wheel platform: {platform}")
        require(
            wheel.get_all("Tag", []) == [f"cp311-abi3-{platform}"],
            "Wheel tag differs from filename",
        )
        return targets[platform]

    if path.name == f"{base}.tgz":
        package = json.loads(entries["package/package.json"])
        require(
            package["name"] == "numresolve" and package["version"] == version,
            "npm archive metadata differs",
        )
        require(
            not package.get("dependencies") and not package.get("optionalDependencies"),
            "Unexpected npm runtime dependencies",
        )
        for name in LICENSES:
            same(entries, f"package/{name}", root / name)
        same(
            entries,
            "package/THIRD-PARTY-NOTICES.txt",
            root / "bindings/javascript/THIRD-PARTY-NOTICES.txt",
        )
        same(
            entries,
            "package/generated/RUST-STDLIB.html",
            root / "licenses/RUST-STDLIB.html",
        )
        for name in (
            "dist/node.js",
            "dist/node.d.ts",
            "dist/browser.js",
            "dist/browser.d.ts",
            "generated/core.js",
            "generated/core_bg.wasm",
        ):
            require(f"package/{name}" in entries, f"Missing npm archive member: {name}")
        require(
            entries["package/generated/core_bg.wasm"].startswith(b"\0asm"),
            "Invalid WASM header",
        )
        return "npm"

    raise ValueError(f"Unexpected artifact: {path.name}")


def verify_artifacts(
    directory: Path,
    version: str,
    local: bool,
    root: Path = ROOT,
    *,
    require_checksums: bool = False,
) -> None:
    manifest = directory / "SHA256SUMS"
    require(not manifest.is_symlink(), "Checksum manifest is a symlink")
    if require_checksums:
        require(manifest.is_file(), "Missing SHA256SUMS")
    required = {"crate", "sdist", "npm", "wheel-macosx", "wheel-manylinux", "wheel-win"}
    if local:
        required = {"crate", "sdist", "npm", "wheel-macosx"}
    found = set()
    checksums = []
    for path in sorted(directory.rglob("*")):
        require(not path.is_symlink(), f"Artifact path is a symlink: {path}")
        if not path.is_file() or path == manifest:
            continue
        relative = path.relative_to(directory).as_posix()
        validate_path(relative)
        kind = verify_archive(path, version, root)
        require(kind not in found, f"Duplicate artifact kind: {kind}")
        found.add(kind)
        relative = path.relative_to(directory).as_posix()
        checksums.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {relative}")
        print(f"{kind}: {relative} ({path.stat().st_size:,} bytes)")
    require(
        found == required,
        f"Artifact set differs: missing {sorted(required - found)}, extra {sorted(found - required)}",
    )
    expected = ("\n".join(checksums) + "\n").encode("utf-8")
    if manifest.exists():
        require(
            manifest.is_file() and manifest.read_bytes() == expected,
            "Checksum manifest differs",
        )
    else:
        # Exclusive creation prevents replacing an independently supplied manifest.
        with manifest.open("xb") as file:
            file.write(expected)
    print(f"Verified {len(found)} artifacts for {version}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--artifacts", type=Path)
    parser.add_argument(
        "--local", action="store_true", help="Check the local macOS-only wheel set"
    )
    parser.add_argument(
        "--rust", action="store_true", help="Print the pinned release toolchain"
    )
    parser.add_argument(
        "--verify-only",
        action="store_true",
        help="Require and verify the existing SHA256SUMS without writing",
    )
    args = parser.parse_args()
    if args.verify_only and not args.artifacts:
        parser.error("--verify-only requires --artifacts")
    if args.rust:
        print(RELEASE_RUST)
        return
    version = verify_versions()
    if args.artifacts:
        verify_artifacts(
            args.artifacts, version, args.local, require_checksums=args.verify_only
        )
    else:
        print(f"All package versions agree: {version}; release Rust: {RELEASE_RUST}")


if __name__ == "__main__":
    main()
