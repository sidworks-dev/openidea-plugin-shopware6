#!/usr/bin/env python3
"""Build a reproducible unsigned .oiplugin; optionally validate with the official CLI."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Require openidea-plugin and validate the final package")
    args = parser.parse_args()
    if args.check and not shutil.which("openidea-plugin"):
        parser.error("--check requires the official openidea-plugin tool on PATH")
    subprocess.run(["cargo", "build", "--locked", "--release", "--target", "wasm32-wasip2"], cwd=ROOT, check=True)
    manifest = tomllib.loads((ROOT / "plugin.toml").read_text())
    distribution = ROOT / "dist"
    distribution.mkdir(exist_ok=True)
    component = ROOT / manifest["wasm"]
    shutil.copyfile(ROOT / "target/wasm32-wasip2/release/openidea_plugin_shopware6.wasm", component)
    files = ["plugin.toml", manifest["wasm"], "README.md", "LICENSE", "NOTICE"]
    for snippet in manifest["contributes"]["snippets"]:
        path = snippet["path"]
        json.loads((ROOT / path).read_text())
        files.append(path)
    package = distribution / f"{manifest['id']}-{manifest['version']}.oiplugin"
    with zipfile.ZipFile(package, "w", compression=zipfile.ZIP_DEFLATED) as bundle:
        for path in sorted(files):
            info = zipfile.ZipInfo(path, date_time=(1980, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o100644 << 16
            bundle.writestr(info, (ROOT / path).read_bytes())
    if args.check:
        subprocess.run(["openidea-plugin", "check", str(package)], cwd=ROOT, check=True)
    print(package)


if __name__ == "__main__":
    main()
