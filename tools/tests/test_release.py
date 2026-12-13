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
    verify_versions,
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


if __name__ == "__main__":
    unittest.main()
