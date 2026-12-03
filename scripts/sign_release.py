#!/usr/bin/env python3
"""Sign verified CI artifacts with the official OpenIDEA CLI before publication."""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import shutil
import subprocess
import tempfile
import tomllib
import zipfile

from build import archive
from release import ROOT, metadata


def extract(package, destination):
    with zipfile.ZipFile(package) as bundle:
        names = bundle.namelist()
        if len(set(names)) != len(names):
            raise ValueError("Duplicate archive entries")
        for name in names:
            path = PurePosixPath(name)
            if path.is_absolute() or ".." in path.parts or "\\" in name:
                raise ValueError("Unsafe archive path")
        bundle.extractall(destination)
    return {name: destination / name for name in names if not name.endswith("/")}


def sign(distribution, key, cli="openidea-plugin", root=ROOT):
    version, manifest = metadata(root)
    public = (root / "marketplace/sidworks.pub").read_text().strip()
    package = distribution / f"{manifest['id']}-{version}.oiplugin"
    manual = distribution / f"{manifest['id']}-{version}-manual.oiplugin"
    setup = distribution / f"shopware6-openidea-{version}-setup.zip"
    verified = set()
    for line in (distribution / "SHA256SUMS").read_text().splitlines():
        expected, name = line.split()
        if name in verified or Path(name).name != name or hashlib.sha256((distribution / name).read_bytes()).hexdigest() != expected:
            raise ValueError("Release artifact checksum mismatch")
        verified.add(name)
    if verified != {package.name, manual.name, setup.name}:
        raise ValueError("Release checksums must cover exactly the marketplace, manual and setup packages")
    if package.read_bytes() != manual.read_bytes():
        raise ValueError("Signing expects matching unsigned CI packages")
    with zipfile.ZipFile(manual) as bundle:
        if "SIGNATURE.json" in bundle.namelist():
            raise ValueError("Manual installation package must be unsigned")
    with zipfile.ZipFile(setup) as bundle:
        nested_manual = f"shopware6-openidea-{version}/dist/{manual.name}"
        installers = {name for name in bundle.namelist() if name.endswith(".oiplugin")}
        if installers != {nested_manual} or bundle.read(nested_manual) != manual.read_bytes():
            raise ValueError("Setup bundle must contain exactly the unsigned manual package")
    with tempfile.TemporaryDirectory(prefix="openidea-sign-") as temporary:
        staging = Path(temporary)
        files = extract(package, staging / "package")
        packed_manifest = tomllib.loads(files["plugin.toml"].read_text())
        if any(packed_manifest[k] != manifest[k] for k in ["id", "version"]):
            raise ValueError("Package does not match the release metadata")
        official = staging / "official.oiplugin"
        subprocess.run([cli, "pack", str(staging / "package"), "--key", str(key),
                        "--publisher", "sidworks", "--out", str(official)], check=True)
        with zipfile.ZipFile(official) as signed:
            signature = signed.read("SIGNATURE.json")
        signer = json.loads(signature)
        if signer["publisher"] != "sidworks" or signer["key"] != public:
            raise ValueError("Signing key does not match the registered Sidworks public key")
        signature_path = staging / "SIGNATURE.json"
        signature_path.write_bytes(signature)
        files["SIGNATURE.json"] = signature_path
        signed_package = staging / package.name
        # Preserve every original payload file, including README images the CLI
        # does not collect. Its signature covers the same manifest references.
        archive(signed_package, files)
        subprocess.run([cli, "check", str(signed_package)], check=True)
        trust = staging / "trust"
        trust.mkdir()
        (trust / "index.json").write_text(json.dumps({
            "format": 1,
            "publishers": [{"id": "sidworks", "name": "Sidworks", "keys": [{"key": public}]}],
            "plugins": [], "revoked": [],
        }))
        shutil.copyfile(signed_package, trust / package.name)
        # This checks both the cryptographic signature and publisher ownership,
        # using only the public key committed in the source repository.
        subprocess.run([cli, "index", str(trust)], check=True)
        shutil.copyfile(signed_package, package)
    (distribution / "SHA256SUMS").write_text("".join(
        f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}\n" for path in [package, manual, setup]
    ))
    print(f"Signed {manifest['id']} {version}; manual installer and setup bundle verified; checksums updated")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--key", required=True, type=Path, help="Private key file; never included in the artifacts")
    parser.add_argument("--directory", default=ROOT / "dist", type=Path)
    parser.add_argument("--cli", default="openidea-plugin")
    args = parser.parse_args()
    sign(args.directory.resolve(), args.key.resolve(), args.cli)


if __name__ == "__main__":
    main()
