#!/usr/bin/env python3
"""Conservatively preserve original license files from each locked adapter graph."""

import argparse
import json
import subprocess
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ADAPTERS = ("python", "javascript")
LICENSE_PREFIXES = ("license", "licence", "copyright", "copying", "notice")


def registry_packages(adapter: Path) -> list[dict]:
    metadata = json.loads(
        subprocess.check_output(
            [
                "cargo",
                "metadata",
                "--locked",
                "--offline",
                "--format-version",
                "1",
                "--manifest-path",
                str(adapter / "Cargo.toml"),
            ]
        )
    )
    packages = [package for package in metadata["packages"] if package["source"]]
    lock = tomllib.loads((adapter / "Cargo.lock").read_text(encoding="utf-8"))
    expected = {
        (p["name"], p["version"], p["source"]) for p in lock["package"] if "source" in p
    }
    actual = {(p["name"], p["version"], p["source"]) for p in packages}
    if actual != expected:
        raise ValueError("Cargo metadata and locked package inventory differ")
    return sorted(packages, key=lambda p: (p["name"], p["version"]))


def render(adapter: Path) -> str:
    packages = registry_packages(adapter)
    sections: dict[str, list[str]] = {}
    inventory = [
        "Third-party Rust dependency notices",
        "",
        "Original license and notice files from the locked dependency graph.",
        "Includes build-time dependencies conservatively; not every listed crate",
        "is necessarily linked into a particular binary.",
        "",
        "Package inventory (declared license expressions):",
    ]
    for p in packages:
        label = f"{p['name']} {p['version']}"
        if not p["license"] or not p["source"].startswith("registry+"):
            raise ValueError(f"Unreviewed license or source: {label}")
        inventory.append(f"- {label}: {p['license']}")
        root = Path(p["manifest_path"]).parent
        files = sorted(
            f
            for f in root.rglob("*")
            if f.is_file()
            and f.name.lower().startswith(LICENSE_PREFIXES)
            and f.suffix.lower() in ("", ".txt", ".md", ".rst", ".html")
        )
        if p.get("license_file"):
            declared = root / p["license_file"]
            if declared not in files:
                files.append(declared)
                files.sort()
        if not files:
            raise ValueError(f"No original license files found: {label}")
        for file in files:
            original = file.read_text(encoding="utf-8")
            if not original.strip():
                raise ValueError(
                    f"Empty license file: {label}/{file.relative_to(root)}"
                )
            sections.setdefault(original, []).append(
                f"{label} / {file.relative_to(root).as_posix()}"
            )
    for original, labels in sections.items():
        inventory.extend(["", "=" * 72, *labels, "-" * 72, original.rstrip("\n")])
    return "\n".join(inventory) + "\n"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    for name in ADAPTERS:
        adapter = ROOT / "bindings" / name
        result = render(adapter).encode("utf-8")
        output = adapter / "THIRD-PARTY-NOTICES.txt"
        if args.check:
            if not output.is_file() or output.read_bytes() != result:
                raise SystemExit(
                    f"Notices need regeneration: {output.relative_to(ROOT)}"
                )
        else:
            output.write_bytes(result)
        print(f"{name}: {len(result):,} bytes of original notices")


if __name__ == "__main__":
    main()
