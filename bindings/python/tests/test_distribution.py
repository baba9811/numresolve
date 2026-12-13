import tomllib
import unittest
from importlib.metadata import distribution
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]


class DistributionTests(unittest.TestCase):
    def test_installed_metadata_and_licenses(self) -> None:
        project = tomllib.loads((ROOT / "pyproject.toml").read_text(encoding="utf-8"))[
            "project"
        ]
        installed = distribution("numresolve")
        self.assertEqual(installed.version, project["version"])
        self.assertEqual(
            installed.metadata["Requires-Python"], project["requires-python"]
        )
        self.assertEqual(installed.metadata["License-Expression"], project["license"])
        self.assertFalse(installed.requires)
        files = {file.as_posix(): file for file in installed.files or ()}
        self.assertIn("numresolve/py.typed", files)
        self.assertIn("numresolve/_native.pyi", files)
        for name in ("LICENSE-MIT", "LICENSE-APACHE", "LICENSE-UNICODE"):
            path = next(
                (file for file in files if file.endswith("/licenses/" + name)), None
            )
            self.assertIsNotNone(path, name)
            assert path is not None
            self.assertEqual(
                installed.locate_file(files[path]).read_bytes(),
                (ROOT / name).read_bytes(),
            )

    def test_bundled_dependency_notices(self) -> None:
        installed = distribution("numresolve")
        files = {file.as_posix(): file for file in installed.files or ()}
        for relative in (
            "bindings/python/THIRD-PARTY-NOTICES.txt",
            "licenses/RUST-STDLIB.html",
        ):
            path = next(
                (file for file in files if file.endswith("/licenses/" + relative)), None
            )
            self.assertIsNotNone(path, relative)
            assert path is not None
            self.assertEqual(
                installed.locate_file(files[path]).read_bytes(),
                (ROOT / relative).read_bytes(),
            )
