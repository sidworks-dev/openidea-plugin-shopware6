#!/usr/bin/env python3
"""Build reproducible marketplace and manual packages; optionally validate with the official CLI."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import zipfile
from release import metadata

ROOT = Path(__file__).resolve().parents[1]


def package_files(manifest):
    files = {"plugin.toml", manifest["wasm"], "README.md", "LICENSE", "NOTICE", manifest["change-notes-file"], ".github/assets/readme/sidworks-logo.png", "compat/SHOPWARE-PHPSTORM-LICENSE"}
    for key in ("icon", "icon-dark"):
        if manifest.get(key):
            files.add(manifest[key])
    for snippet in manifest["contributes"].get("snippets", []):
        json.loads((ROOT / snippet["path"]).read_text())
        files.add(snippet["path"])
    files.update(template["path"] for template in manifest["contributes"].get("fileTemplates", []))
    for point in ("views", "dialogs"):
        for declaration in manifest["contributes"].get(point, []):
            if declaration.get("web"):
                directory = (ROOT / declaration["web"]).parent
                files.update(path.relative_to(ROOT).as_posix() for path in directory.rglob("*") if path.is_file())
    return {path: ROOT / path for path in sorted(files)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Require openidea-plugin and validate the final package")
    args = parser.parse_args()
    if args.check and not shutil.which("openidea-plugin"):
        parser.error("--check requires the official openidea-plugin tool on PATH")
    version, manifest = metadata(ROOT)
    subprocess.run(["cargo", "build", "--locked", "--release", "--target", "wasm32-wasip2"], cwd=ROOT, check=True)
    distribution = ROOT / "dist"
    distribution.mkdir(exist_ok=True)
    component = ROOT / manifest["wasm"]
    shutil.copyfile(ROOT / "target/wasm32-wasip2/release/openidea_plugin_shopware6.wasm", component)
    package = distribution / f"{manifest['id']}-{manifest['version']}.oiplugin"
    archive(package, package_files(manifest))
    manual = distribution / f"{manifest['id']}-{manifest['version']}-manual.oiplugin"
    shutil.copyfile(package, manual)
    if args.check:
        subprocess.run(["openidea-plugin", "check", str(manual)], cwd=ROOT, check=True)
    setup_bundle = distribution / f"shopware6-openidea-{version}-setup.zip"
    setup_files = [ROOT / path for path in ["plugin.toml", "VERSION", "README.md", "CHANGELOG.md", "LICENSE", "NOTICE", "scripts/setup.py", ".github/assets/readme/sidworks-logo.png"]]
    setup_files += [path for directory in ["compat", "docs"] for path in (ROOT / directory).rglob("*") if path.is_file()]
    setup_files.append(manual)
    prefix = f"shopware6-openidea-{version}/"
    archive(setup_bundle, {prefix + path.relative_to(ROOT).as_posix(): path for path in setup_files})
    checksums = "".join(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}\n" for path in [package, manual, setup_bundle])
    (distribution / "SHA256SUMS").write_text(checksums)
    print(package)
    print(manual)
    print(setup_bundle)


def archive(destination, files):
    with zipfile.ZipFile(destination, "w", compression=zipfile.ZIP_DEFLATED) as bundle:
        for name, path in sorted(files.items()):
            info = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o100644 << 16
            bundle.writestr(info, path.read_bytes())


if __name__ == "__main__":
    main()
