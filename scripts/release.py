#!/usr/bin/env python3
"""Release like SidTree: version, changelog notes, commit, tag and an atomic push.

Usage: python3 scripts/release.py 0.2.0 [--dry-run]
       python3 scripts/release.py --notes v0.2.0 [--output notes.md]
       python3 scripts/release.py --check
"""
import argparse
from pathlib import Path
import re
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
VERSION_RE = re.compile(r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?", re.ASCII)


def validate_version(version):
    match = VERSION_RE.fullmatch(version)
    if not match or any(part.isdigit() and len(part) > 1 and part.startswith("0") for part in (match[4] or "").split(".")):
        raise ValueError(f"Invalid release version: {version}")
    return version


def version_key(version):
    match = VERSION_RE.fullmatch(validate_version(version))
    prerelease = tuple((0, int(p)) if p.isdigit() else (1, p) for p in (match[4] or "").split("."))
    return tuple(int(match[i]) for i in [1, 2, 3]) + (match[4] is None, prerelease)


def metadata(root=ROOT):
    version = validate_version((root / "VERSION").read_text().strip())
    cargo = tomllib.loads((root / "Cargo.toml").read_text())["package"]
    plugin = tomllib.loads((root / "plugin.toml").read_text())
    packages = tomllib.loads((root / "Cargo.lock").read_text())["package"]
    own = [p for p in packages if p["name"] == cargo["name"] and "source" not in p]
    if len(own) != 1 or any(v != version for v in [cargo["version"], plugin["version"], own[0]["version"]]):
        raise ValueError("VERSION, Cargo.toml, Cargo.lock and plugin.toml must have the same version")
    return version, plugin


def section(changelog, version):
    headings = list(re.finditer(r"^## \[([^\]]+)\][^\n]*\n", changelog, re.MULTILINE))
    matches = [(index, heading) for index, heading in enumerate(headings) if heading[1] == version]
    if len(matches) != 1:
        raise ValueError(f"CHANGELOG.md must have exactly one ## [{version}] section")
    index, heading = matches[0]
    end = headings[index + 1].start() if index + 1 < len(headings) else len(changelog)
    notes = changelog[heading.end():end].strip()
    if not notes or not re.search(r"^[-*] \S", notes, re.MULTILINE):
        raise ValueError(f"CHANGELOG.md has no release notes for {version}")
    return notes + "\n"


def release_changelog(changelog, version, date):
    if re.search(rf"^## \[{re.escape(version)}\]", changelog, re.MULTILINE):
        section(changelog, version)
        return changelog
    section(changelog, "Unreleased")
    return re.sub(r"^## \[Unreleased\][^\n]*", f"## [Unreleased]\n\n## [{version}] - {date}", changelog, count=1, flags=re.MULTILINE)


def plan(root, version, date):
    current, _ = metadata(root)
    validate_version(version)
    if version_key(version) < version_key(current):
        raise ValueError(f"Cannot release {version} below the current version {current}")
    changelog = release_changelog((root / "CHANGELOG.md").read_text(), version, date)
    contents = {"VERSION": version + "\n", "CHANGELOG.md": changelog}
    for path in ["Cargo.toml", "plugin.toml"]:
        contents[path], count = re.subn(r'^version = "[^"\n]+"$', f'version = "{version}"', (root / path).read_text(), count=1, flags=re.MULTILINE)
        if count != 1:
            raise ValueError(f"Cannot update version in {path}")
    lock = (root / "Cargo.lock").read_text()
    name = tomllib.loads((root / "Cargo.toml").read_text())["package"]["name"]
    pattern = rf'(\[\[package\]\]\nname = "{re.escape(name)}"\nversion = ")[^"\n]+(")'
    contents["Cargo.lock"], count = re.subn(pattern, lambda m: m[1] + version + m[2], lock)
    if count != 1:
        raise ValueError("Cannot update this package in Cargo.lock")
    changes = {path: content for path, content in contents.items() if (root / path).read_text() != content}
    return changes, section(changelog, version)


def git(root, *args):
    return subprocess.check_output(["git", *args], cwd=root, text=True).strip()


def publish_tag(root, version, dry_run=False):
    from datetime import date
    changes, notes = plan(root, version, date.today().isoformat())
    tag = f"v{version}"
    if dry_run:
        print(f"Release {tag}\nUpdate: {', '.join(changes) or 'versions already match'}\n\n{notes}")
        print("An actual release requires a clean main branch. It commits version changes, tags and pushes main + tag atomically.")
        return
    if git(root, "status", "--porcelain"):
        raise ValueError("Working tree is not clean. Commit the changelog and other changes first")
    if git(root, "symbolic-ref", "--short", "HEAD") != "main":
        raise ValueError("Release from the main branch")
    if git(root, "tag", "--list", tag) or git(root, "ls-remote", "--tags", "origin", f"refs/tags/{tag}"):
        raise ValueError(f"Tag {tag} already exists")
    for path, content in changes.items():
        (root / path).write_text(content)
    if changes:
        subprocess.run(["git", "add", "--", *changes], cwd=root, check=True)
        subprocess.run(["git", "commit", "-m", f"Release {version}"], cwd=root, check=True)
    subprocess.run(["git", "tag", "-a", tag, "-m", f"Shopware 6 OpenIDEA Plugin {version}"], cwd=root, check=True)
    subprocess.run(["git", "push", "--atomic", "origin", "HEAD:refs/heads/main", f"refs/tags/{tag}"], cwd=root, check=True)
    print(f"Tagged {tag}. GitHub Actions will validate, build and publish the release with its changelog notes.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("version", nargs="?")
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument("--notes", metavar="TAG", help="Validate a v<version> tag name and print its changelog section")
    parser.add_argument("--output", type=Path)
    parser.add_argument("--check", action="store_true", help="Check version consistency and the current changelog entry")
    args = parser.parse_args()
    try:
        if args.notes:
            current, _ = metadata()
            if args.notes != f"v{current}":
                raise ValueError(f"Tag {args.notes} does not match VERSION {current}")
            notes = section((ROOT / "CHANGELOG.md").read_text(), current)
            if args.output:
                args.output.write_text(notes)
            else:
                print(notes, end="")
        elif args.check:
            version, _ = metadata()
            section((ROOT / "CHANGELOG.md").read_text(), version)
            print(f"OK: version {version} and release notes are consistent")
        elif args.version:
            publish_tag(ROOT, args.version, args.dry_run)
        else:
            parser.error("Specify a version, --notes TAG or --check")
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Release failed: {error}\n")


if __name__ == "__main__":
    main()
