import shutil
import tempfile
import unittest
from pathlib import Path

from tools.verify_release import ROOT, validate_path, verify_artifacts, verify_versions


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


if __name__ == "__main__":
    unittest.main()
