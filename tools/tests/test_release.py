import base64
import hashlib
import shutil
import stat
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch

from tools.verify_release import (
    ROOT,
    read_archive,
    validate_path,
    verify_artifacts,
    verify_source_members,
    verify_versions,
    verify_wheel_record,
)


class ReleaseVerificationTests(unittest.TestCase):
    def test_repository_versions_agree(self) -> None:
        self.assertRegex(verify_versions(), r"^\d+\.\d+\.\d+$")

    def test_version_drift_is_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for relative in (
                "Cargo.toml",
                "Cargo.lock",
                "pyproject.toml",
                "bindings/python/Cargo.toml",
                "bindings/python/Cargo.lock",
                "bindings/javascript/Cargo.toml",
                "bindings/javascript/Cargo.lock",
                "bindings/javascript/package.json",
                "bindings/javascript/package-lock.json",
                "licenses/RUST-STDLIB.html",
            ):
                target = root / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / relative, target)
            project = root / "pyproject.toml"
            version = verify_versions(root)
            project.write_text(
                project.read_text().replace(
                    f'version = "{version}"', 'version = "999.0.0"', 1
                )
            )
            with self.assertRaisesRegex(
                ValueError, "Python distribution version differs"
            ):
                verify_versions(root)

    def test_missing_release_artifacts_are_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with self.assertRaisesRegex(ValueError, "Artifact set differs"):
                verify_artifacts(root, verify_versions(), False)
            self.assertFalse((root / "SHA256SUMS").exists())

    def test_unsafe_archive_paths_are_rejected(self) -> None:
        for path in (
            "../secret",
            "/tmp/secret",
            "package/../secret",
            "package/.git/config",
            "package/docs/superpowers/log",
            "package/target/build",
            "package\\secret",
        ):
            with self.subTest(path=path), self.assertRaises(ValueError):
                validate_path(path)
        validate_path("package/generated/core_bg.wasm")

    def test_existing_checksums_are_not_replaced(self) -> None:
        kinds = {
            "a.crate": "crate",
            "b.tar.gz": "sdist",
            "c.tgz": "npm",
            "d.whl": "wheel-macosx",
        }
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for name in kinds:
                (root / name).write_bytes(name.encode())
            with patch(
                "tools.verify_release.verify_archive",
                side_effect=lambda path, *_: kinds[path.name],
            ):
                verify_artifacts(root, "0.1.0", True)
                manifest = root / "SHA256SUMS"
                original = manifest.read_bytes()
                (root / "c.tgz").write_bytes(b"changed")
                with self.assertRaisesRegex(ValueError, "Checksum manifest differs"):
                    verify_artifacts(root, "0.1.0", True)
                self.assertEqual(manifest.read_bytes(), original)

    def test_read_only_verification_requires_manifest(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            with self.assertRaisesRegex(ValueError, "Missing SHA256SUMS"):
                verify_artifacts(Path(directory), "0.1.0", True, require_checksums=True)

    def test_noncanonical_archive_paths_are_rejected(self) -> None:
        for path in (
            "package//file",
            "package/./file",
            "C:/file",
            "package/.env",
            "package/file\n",
        ):
            with self.subTest(path=path), self.assertRaises(ValueError):
                validate_path(path)

    def test_zip_symlinks_are_not_regular_files(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "test.whl"
            entry = zipfile.ZipInfo("numresolve/link")
            entry.create_system = 3
            entry.external_attr = (stat.S_IFLNK | 0o777) << 16
            with zipfile.ZipFile(path, "w") as archive:
                archive.writestr(entry, "target")
            with self.assertRaisesRegex(ValueError, "Unexpected non-file"):
                read_archive(path)

    def test_source_archive_has_exact_contents(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "lib.rs").write_bytes(b"pub fn parse() {}\n")
            entries = {
                "package/lib.rs": (root / "lib.rs").read_bytes(),
                "package/generated": b"metadata",
            }
            expected = {"package/lib.rs": root / "lib.rs"}
            verify_source_members(entries, expected, {"package/generated"})
            for changed in (
                {"package/lib.rs": b"modified", "package/generated": b"metadata"},
                {"package/generated": b"metadata"},
                {**entries, "package/extra.rs": b"unexpected"},
                {"package/lib.rs": entries["package/lib.rs"]},
            ):
                with self.subTest(entries=changed), self.assertRaises(ValueError):
                    verify_source_members(changed, expected, {"package/generated"})

    def test_wheel_record_covers_exact_file_hashes_and_sizes(self) -> None:
        record = "numresolve-0.1.0.dist-info/RECORD"
        name = "numresolve/__init__.py"
        data = b"exact source\n"
        digest = (
            base64.urlsafe_b64encode(hashlib.sha256(data).digest())
            .rstrip(b"=")
            .decode()
        )
        row = f"{name},sha256={digest},{len(data)}\n"
        tail = f"{record},,\n"
        entries = {name: data, record: (row + tail).encode()}
        verify_wheel_record(entries, record)
        bad_records = [
            tail,
            row + row + tail,
            row.replace(f",{len(data)}", ",1") + tail,
            row.replace(digest, "incorrect") + tail,
            row + f"{record},sha256={digest},0\n",
            row + "absent.py,sha256=bad,3\n" + tail,
            f"{name},,\n" + tail,
        ]
        for invalid in bad_records:
            with self.subTest(record=invalid), self.assertRaises(ValueError):
                verify_wheel_record({**entries, record: invalid.encode()}, record)
        with self.assertRaises(ValueError):
            verify_wheel_record({**entries, name: b"tampered"}, record)
        with self.assertRaises(ValueError):
            verify_wheel_record({**entries, "unexpected.py": b"extra"}, record)


if __name__ == "__main__":
    unittest.main()
