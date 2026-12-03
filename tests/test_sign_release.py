import hashlib
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import sign_release


class SigningTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.dist = self.root / "dist"
        self.dist.mkdir()
        self.package = self.dist / "sidworks.shopware6-1.0.0.oiplugin"
        self.manual = self.dist / "sidworks.shopware6-1.0.0-manual.oiplugin"
        self.setup = self.dist / "shopware6-openidea-1.0.0-setup.zip"
        manifest = 'id = "sidworks.shopware6"\nversion = "1.0.0"\n'
        for path, content in {
            "VERSION": "1.0.0\n", "plugin.toml": manifest,
            "Cargo.toml": '[package]\nname = "shopware"\nversion = "1.0.0"\n',
            "Cargo.lock": 'version = 4\n[[package]]\nname = "shopware"\nversion = "1.0.0"\n',
            "marketplace/sidworks.pub": "expected-public-key\n",
            "private.key": "private-test-seed",
        }.items():
            target = self.root / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(content)
        self.payload = {"plugin.toml": manifest.encode(), "dist/plugin.wasm": b"component",
                        ".github/assets/logo.png": b"logo", "README.md": b"readme"}
        with zipfile.ZipFile(self.package, "w") as archive:
            for name, data in self.payload.items():
                archive.writestr(name, data)
        self.manual.write_bytes(self.package.read_bytes())
        with zipfile.ZipFile(self.setup, "w") as archive:
            archive.writestr("shopware6-openidea-1.0.0/scripts/setup.py", b"setup")
            archive.writestr("shopware6-openidea-1.0.0/dist/" + self.manual.name, self.manual.read_bytes())
        self.checksums()

    def checksums(self):
        (self.dist / "SHA256SUMS").write_text("".join(
            f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.name}\n" for p in [self.package, self.manual, self.setup]
        ))

    def signer(self, key="expected-public-key"):
        def run(args, **kwargs):
            if args[1] == "pack":
                with zipfile.ZipFile(args[-1], "w") as archive:
                    archive.writestr("SIGNATURE.json", json.dumps({"publisher": "sidworks", "key": key}))
            elif args[1] == "index":
                index = json.loads((Path(args[2]) / "index.json").read_text())
                self.assertEqual(index["publishers"][0]["keys"], [{"key": "expected-public-key"}])
        return patch.object(sign_release.subprocess, "run", side_effect=run)

    def test_signed_marketplace_package_preserves_unsigned_manual_and_setup_packages(self):
        original_manual, original_setup = self.manual.read_bytes(), self.setup.read_bytes()
        with self.signer():
            sign_release.sign(self.dist, self.root / "private.key", root=self.root)
        with zipfile.ZipFile(self.package) as archive:
            self.assertEqual(set(archive.namelist()), set(self.payload) | {"SIGNATURE.json"})
            for name, data in self.payload.items():
                self.assertEqual(archive.read(name), data)
            self.assertNotIn(b"private-test-seed", b"".join(archive.read(name) for name in archive.namelist()))
        with zipfile.ZipFile(self.setup) as archive:
            self.assertEqual(archive.read("shopware6-openidea-1.0.0/dist/" + self.manual.name), original_manual)
            self.assertEqual(archive.read("shopware6-openidea-1.0.0/scripts/setup.py"), b"setup")
        self.assertEqual(self.manual.read_bytes(), original_manual)
        self.assertEqual(self.setup.read_bytes(), original_setup)
        with zipfile.ZipFile(self.manual) as archive:
            self.assertNotIn("SIGNATURE.json", archive.namelist())
            self.assertEqual(archive.read("dist/plugin.wasm"), self.payload["dist/plugin.wasm"])
        before = (self.dist / "SHA256SUMS").read_bytes()
        self.checksums()
        self.assertEqual((self.dist / "SHA256SUMS").read_bytes(), before)

    def test_wrong_signing_key_does_not_replace_published_artifacts(self):
        before = [p.read_bytes() for p in [self.package, self.setup]]
        with self.signer("another-key"), self.assertRaisesRegex(ValueError, "registered Sidworks"):
            sign_release.sign(self.dist, self.root / "private.key", root=self.root)
        self.assertEqual([p.read_bytes() for p in [self.package, self.setup]], before)

    def test_signed_manual_installers_fail_before_signing(self):
        with zipfile.ZipFile(self.package, "a") as archive:
            archive.writestr("SIGNATURE.json", "{}")
        self.manual.write_bytes(self.package.read_bytes())
        self.checksums()
        with patch.object(sign_release.subprocess, "run") as cli, self.assertRaisesRegex(ValueError, "must be unsigned"):
            sign_release.sign(self.dist, self.root / "private.key", root=self.root)
        cli.assert_not_called()

    def test_tampered_or_incomplete_ci_artifacts_fail_before_signing(self):
        self.package.write_bytes(b"changed")
        with patch.object(sign_release.subprocess, "run") as cli, self.assertRaisesRegex(ValueError, "checksum"):
            sign_release.sign(self.dist, self.root / "private.key", root=self.root)
        cli.assert_not_called()
        self.checksums()
        checksum = (self.dist / "SHA256SUMS").read_text().splitlines()[0] + "\n"
        (self.dist / "SHA256SUMS").write_text(checksum)
        with patch.object(sign_release.subprocess, "run") as cli, self.assertRaisesRegex(ValueError, "exactly"):
            sign_release.sign(self.dist, self.root / "private.key", root=self.root)
        cli.assert_not_called()

    def test_archive_paths_cannot_escape_the_signing_workspace(self):
        with zipfile.ZipFile(self.package, "w") as archive:
            archive.writestr("../outside.key", "data")
        with self.assertRaisesRegex(ValueError, "Unsafe archive"):
            sign_release.extract(self.package, self.root / "staging")
        self.assertFalse((self.root / "outside.key").exists())

    def test_setup_cannot_point_to_the_marketplace_installer(self):
        with zipfile.ZipFile(self.setup, "w") as archive:
            archive.writestr("shopware6-openidea-1.0.0/dist/" + self.package.name, self.package.read_bytes())
        self.checksums()
        with patch.object(sign_release.subprocess, "run") as cli, self.assertRaisesRegex(ValueError, "exactly the unsigned manual"):
            sign_release.sign(self.dist, self.root / "private.key", root=self.root)
        cli.assert_not_called()


if __name__ == "__main__":
    unittest.main()
