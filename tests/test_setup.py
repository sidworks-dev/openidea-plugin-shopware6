import base64
import importlib.util
import json
from pathlib import Path
import tempfile
import tomllib
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("setup", ROOT / "scripts/setup.py")
setup = importlib.util.module_from_spec(spec)
spec.loader.exec_module(setup)


class SetupTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.config = self.root / "configuration"
        self.server = self.root / "bin/shopware-lsp"
        self.server.parent.mkdir()
        self.server.write_text("fixture executable")
        self.server.chmod(0o755)

    def install(self):
        setup.install(self.config, self.server)

    def test_existing_settings_and_servers_survive_and_uninstall_is_exact(self):
        language = self.config / "languages/php.toml"
        language.parent.mkdir(parents=True)
        original = b'id = "php"\nname = "My PHP"\n# personal settings\n[[language-servers]]\nname="custom"\ncommand="custom-php"\n'
        language.write_bytes(original)
        settings = self.config / "settings.toml"
        settings.write_text("# untouched")
        self.install()
        parsed = tomllib.loads(language.read_text())
        self.assertEqual([s["name"] for s in parsed["language-servers"]], ["custom", "shopware-lsp"])
        self.assertEqual(parsed["name"], "My PHP")
        setup.doctor(self.config)
        setup.uninstall(self.config)
        self.assertEqual(language.read_bytes(), original)
        self.assertFalse((self.config / "languages/twig.toml").exists())
        self.assertEqual(settings.read_text(), "# untouched")

    def test_install_is_idempotent(self):
        self.install()
        state = (self.config / setup.STATE).read_bytes()
        self.install()
        self.assertEqual((self.config / setup.STATE).read_bytes(), state)

    def test_manual_changes_block_whole_uninstall(self):
        self.install()
        path = self.config / "languages/xml.toml"
        path.write_text(path.read_text() + "\n# user edit\n")
        with self.assertRaisesRegex(ValueError, "changed after setup"):
            setup.uninstall(self.config)
        self.assertTrue((self.config / "languages/php.toml").exists())
        self.assertIn("user edit", path.read_text())

    def test_conflicting_registration_is_rejected_before_any_write(self):
        directory = self.config / "languages"
        directory.mkdir(parents=True)
        (directory / "twig.toml").write_text('id="twig"\nname="Twig"\n[[language-servers]]\nname="shopware-lsp"\ncommand="custom"\n')
        with self.assertRaisesRegex(ValueError, "already exists"):
            self.install()
        self.assertFalse((directory / "php.toml").exists())
        self.assertFalse((self.config / setup.STATE).exists())

    def test_invalid_existing_toml_and_mismatched_language_are_not_overwritten(self):
        directory = self.config / "languages"
        directory.mkdir(parents=True)
        path = directory / "php.toml"
        path.write_text('id="other"\nname="Other"\n')
        with self.assertRaisesRegex(ValueError, "does not match"):
            self.install()
        path.write_text('invalid=[')
        with self.assertRaises(ValueError):
            self.install()
        self.assertEqual(path.read_text(), 'invalid=[')

    def test_symlink_to_external_settings_is_not_replaced(self):
        directory = self.config / "languages"
        directory.mkdir(parents=True)
        outside = self.root / "external.toml"
        outside.write_text('id="php"\nname="PHP"\n')
        try:
            (directory / "php.toml").symlink_to(outside)
        except OSError:
            self.skipTest("Symlinks are unavailable")
        with self.assertRaisesRegex(ValueError, "symlink"):
            self.install()
        self.assertTrue((directory / "php.toml").is_symlink())

    def test_failed_install_restores_all_preceding_files(self):
        original_write = setup.atomic_write
        def fail_on_xml(path, data):
            if path.name == "xml.toml":
                raise OSError("simulated write failure")
            original_write(path, data)
        with patch.object(setup, "atomic_write", side_effect=fail_on_xml):
            with self.assertRaisesRegex(OSError, "simulated"):
                self.install()
        self.assertFalse((self.config / "languages/php.toml").exists())
        self.assertFalse((self.config / setup.STATE).exists())

    def test_profile_and_unsupported_client_commands_are_explicit(self):
        self.install()
        parsed = tomllib.loads((self.config / "languages/twig.toml").read_text())
        server = parsed["language-servers"][-1]
        self.assertTrue(server["require-root-marker"])
        self.assertFalse(server["initialization-options"]["allowUnsupportedProject"])
        client = server["initialization-options"]["shopwareClient"]
        self.assertEqual(client, {"protocolVersion":1,"presentationProfile":"framework","supportedCommands":[]})

    def test_windows_executable_is_valid_toml(self):
        source = b'id="php"\nname="PHP"\n'
        result = setup.augment(source, Path('C:\\Program Files\\Shopware\\shopware-lsp.exe'), "framework")
        self.assertEqual(tomllib.loads(result.decode())["language-servers"][0]["command"], 'C:\\Program Files\\Shopware\\shopware-lsp.exe')

    def test_pinned_defaults_keep_language_ids_grammars_and_debugger(self):
        self.install()
        for language in setup.UPSTREAM["languages"]:
            before = tomllib.loads((ROOT / f"compat/languages/{language}.toml").read_text())
            after = tomllib.loads((self.config / f"languages/{language}.toml").read_text())
            after["language-servers"].pop()
            if "language-servers" not in before:
                del after["language-servers"]
            self.assertEqual(before, after)

    def test_cached_download_requires_pinned_checksum(self):
        with patch.object(setup, "target_asset", return_value="shopware-lsp_0.3.61_darwin_arm64.zip"):
            archive = self.config / "tools/shopware-lsp/0.3.61/shopware-lsp_0.3.61_darwin_arm64.zip"
            archive.parent.mkdir(parents=True)
            archive.write_bytes(b"corrupt or changed download")
            with self.assertRaisesRegex(ValueError,"Checksum mismatch"):
                setup.download_server(self.config)
            self.assertFalse((archive.parent / "shopware-lsp").exists())

    def test_state_paths_cannot_escape_language_directory(self):
        self.config.mkdir()
        (self.config / setup.STATE).write_text(json.dumps({"version":1,"files":{"../../outside":{}}}))
        with self.assertRaisesRegex(ValueError,"Invalid paths"):
            setup.uninstall(self.config)


if __name__ == "__main__":
    unittest.main()
