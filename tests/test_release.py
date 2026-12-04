from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
import sys
import subprocess
import tempfile
import unittest
from unittest.mock import patch
import zipfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import build
import release


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        fixtures = {
            "VERSION": "0.1.0\n",
            "Cargo.toml": '[package]\nname = "openidea-plugin-shopware6"\nversion = "0.1.0"\n',
            "plugin.toml": 'id = "sidworks.shopware6"\nversion = "0.1.0"\n',
            "Cargo.lock": 'version = 4\n\n[[package]]\nname = "openidea-plugin-shopware6"\nversion = "0.1.0"\n\n[[package]]\nname = "dependency"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n',
            "CHANGELOG.md": '# Changelog\n\n## [Unreleased]\n\n## [0.1.0] - 2026-12-03\n\n### Added\n\n- Initial release\n',
        }
        for path, content in fixtures.items():
            (self.root / path).write_text(content)

    def test_release_notes_use_exact_version_and_stop_at_next_section(self):
        changelog = "# Changelog\n\n## [0.1.1] - date\n\n### Fixed\n\n- Correct fix\n\n## [0.1.0] - date\n\n- Old change\n"
        self.assertEqual(release.section(changelog, "0.1.1"), "### Fixed\n\n- Correct fix\n")
        with self.assertRaises(ValueError):
            release.section(changelog, "0.1")

    def test_empty_missing_and_duplicate_notes_are_rejected(self):
        for changelog in ["# Changelog\n", "## [0.1.0]\n\n### Added\n", "## [0.1.0]\n- One\n## [0.1.0]\n- Two\n"]:
            with self.assertRaises(ValueError):
                release.section(changelog, "0.1.0")

    def test_unreleased_notes_are_promoted_and_a_new_empty_section_is_kept(self):
        original = (self.root / "CHANGELOG.md").read_text().replace("## [Unreleased]\n", "## [Unreleased]\n\n### Added\n\n- New route browser\n")
        (self.root / "CHANGELOG.md").write_text(original)
        changes, notes = release.plan(self.root, "0.2.0", "2026-12-03")
        self.assertIn("## [Unreleased]\n\n## [0.2.0] - 2026-12-03", changes["CHANGELOG.md"])
        self.assertEqual(notes, "### Added\n\n- New route browser\n")
        for path, content in changes.items():
            (self.root / path).write_text(content)
        self.assertEqual(release.metadata(self.root)[0], "0.2.0")
        self.assertIn("0.1.0", changes["CHANGELOG.md"])

    def test_existing_version_section_does_not_consume_unreleased(self):
        changelog = (self.root / "CHANGELOG.md").read_text()
        changes, notes = release.plan(self.root, "0.1.0", "2026-12-04")
        self.assertEqual(changes, {})
        self.assertEqual(notes, release.section(changelog, "0.1.0"))

    def test_versions_in_all_four_files_must_match(self):
        (self.root / "VERSION").write_text("9.0.0\n")
        with self.assertRaisesRegex(ValueError, "same version"):
            release.metadata(self.root)

    def test_release_does_not_change_dependencies_in_the_lockfile(self):
        changelog = (self.root / "CHANGELOG.md").read_text() + "\n## [0.2.0]\n\n- Next version\n"
        (self.root / "CHANGELOG.md").write_text(changelog)
        changes, _ = release.plan(self.root, "0.2.0", "2026-12-03")
        import tomllib
        before = tomllib.loads((self.root / "Cargo.lock").read_text())["package"]
        after = tomllib.loads(changes["Cargo.lock"])["package"]
        own = "openidea-plugin-shopware6"
        self.assertEqual([p for p in before if p["name"] != own], [p for p in after if p["name"] != own])

    def test_invalid_versions_and_downgrades_are_rejected(self):
        for version in ["v0.1.0", "0.1", "01.0.0", "0.1.0-01", "0.1.0;echo bad", "-0.1.0", "0.1.0+build"]:
            with self.assertRaises(ValueError):
                release.validate_version(version)
        with self.assertRaisesRegex(ValueError, "below"):
            release.plan(self.root, "0.0.9", "2026-12-03")
        self.assertLess(release.version_key("0.2.0-rc.2"), release.version_key("0.2.0-rc.10"))
        self.assertLess(release.version_key("0.2.0-rc.10"), release.version_key("0.2.0"))

    def test_missing_notes_prevent_a_release(self):
        with self.assertRaisesRegex(ValueError, "no release notes"):
            release.plan(self.root, "0.2.0", "2026-12-03")

    def test_dirty_worktree_is_rejected_without_writing(self):
        before = (self.root / "VERSION").read_bytes()
        with patch.object(release, "git", return_value=" M README.md"):
            with self.assertRaisesRegex(ValueError, "not clean"):
                release.publish_tag(self.root, "0.1.0")
        self.assertEqual((self.root / "VERSION").read_bytes(), before)

    def test_dry_run_never_executes_git_or_writes_files(self):
        with patch.object(release, "git", side_effect=AssertionError("Git must not run")), redirect_stdout(StringIO()) as output:
            release.publish_tag(self.root, "0.1.0", dry_run=True)
        self.assertIn("Release v0.1.0", output.getvalue())
        self.assertEqual((self.root / "VERSION").read_text(), "0.1.0\n")

    def test_archive_has_deterministic_paths_contents_and_timestamps(self):
        source = self.root / "notes.md"
        source.write_text("Release notes\n")
        first, second = self.root / "first.zip", self.root / "second.zip"
        files = {"setup/notes.md": source}
        build.archive(first, files)
        build.archive(second, files)
        self.assertEqual(first.read_bytes(), second.read_bytes())
        with zipfile.ZipFile(first) as bundle:
            self.assertEqual(bundle.read("setup/notes.md"), b"Release notes\n")
            self.assertEqual(bundle.getinfo("setup/notes.md").date_time, (1980, 1, 1, 0, 0, 0))

    def test_gui_assets_and_their_license_are_present_in_the_installable_package(self):
        import tomllib
        manifest = tomllib.loads((ROOT / "plugin.toml").read_text())
        files = build.package_files(manifest)
        required = {"web/scaffold.html", "web/scaffold.mjs", "web/scaffold.css",
                    "web/icons/shopware.svg", "web/icons/plugin.svg", "compat/SHOPWARE-PHPSTORM-LICENSE"}
        self.assertTrue(required.issubset(files))
        self.assertIn(manifest["icon"], files)
        for command in manifest["contributes"]["commands"]:
            if command["icon"].endswith(".svg"):
                self.assertIn(command["icon"], files)
        package = self.root / "gui.oiplugin"
        # A build's WASM is generated later; static resources are already exact.
        build.archive(package, {name:path for name,path in files.items() if name in required})
        with zipfile.ZipFile(package) as archive:
            self.assertEqual(set(archive.namelist()), required)
            for name in required:
                self.assertEqual(archive.read(name), (ROOT / name).read_bytes())

    def test_context_menus_have_one_shopware_root_and_clear_workflow_sections(self):
        import tomllib
        manifest = tomllib.loads((ROOT / "plugin.toml").read_text())
        for location in ("editor.context", "projectView.context"):
            entries = [entry for entry in manifest["contributes"]["menus"] if entry["menu"] == location]
            self.assertEqual({entry.get("submenu") for entry in entries}, {"Shopware"})
            self.assertEqual([entry["command"] for entry in entries],
                             ["new-file", "twig-tools", "translation-tools", "project-tools", "developer-tools"])
            self.assertTrue(all("plugin.sidworks.shopware6.active" in entry["when"] for entry in entries))

    def test_release_commits_versions_and_pushes_an_annotated_tag_atomically(self):
        remote = self.root.parent / (self.root.name + "-remote.git")
        self.addCleanup(lambda: __import__("shutil").rmtree(remote, ignore_errors=True))
        subprocess.run(["git", "init", "--bare", str(remote)], check=True, capture_output=True)
        def run(*args):
            return subprocess.check_output(["git", *args], cwd=self.root, text=True, stderr=subprocess.PIPE).strip()
        run("init", "-b", "main")
        run("config", "user.name", "Release Test")
        run("config", "user.email", "release-test@example.invalid")
        run("config", "commit.gpgsign", "false")
        run("config", "tag.gpgsign", "false")
        run("remote", "add", "origin", str(remote))
        changelog = self.root / "CHANGELOG.md"
        changelog.write_text(changelog.read_text().replace("## [Unreleased]\n", "## [Unreleased]\n\n- Release integration test\n"))
        run("add", ".")
        run("commit", "-m", "Prepare release")
        run("push", "origin", "main")
        with redirect_stdout(StringIO()):
            release.publish_tag(self.root, "0.2.0")
        self.assertEqual(release.metadata(self.root)[0], "0.2.0")
        self.assertEqual(run("status", "--porcelain"), "")
        self.assertEqual(run("cat-file", "-t", "v0.2.0"), "tag")
        remote_head = subprocess.check_output(["git", "--git-dir", str(remote), "rev-parse", "refs/heads/main"], text=True).strip()
        self.assertEqual(remote_head, run("rev-list", "-n", "1", "v0.2.0"))
        with self.assertRaisesRegex(ValueError, "already exists"):
            release.publish_tag(self.root, "0.2.0")


if __name__ == "__main__":
    unittest.main()
