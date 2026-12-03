#!/usr/bin/env python3
"""Install the LSP adapter without replacing OpenIDEA's other language settings.

Python 3.11+, standard library only. Use --config-dir for a portable install or
an isolated test. Global settings and projects are never edited.
"""
import argparse
import base64
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import stat
import sys
import tempfile
import tomllib
import urllib.request
import zipfile

ROOT = Path(__file__).resolve().parents[1]
UPSTREAM = json.loads((ROOT / "compat/upstream.json").read_text())
STATE = "shopware6-language-setup.json"
MARKER = "# Added by sidworks.shopware6; remove with scripts/setup.py uninstall"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def default_config_dir():
    override = os.environ.get("OPENIDEA_CONFIG_DIR")
    if override:
        if not Path(override).is_absolute():
            raise ValueError("OPENIDEA_CONFIG_DIR must be absolute")
        return Path(override) / "ai.l0ng.openidea"
    if sys.platform == "darwin":
        return Path.home() / "Library/Application Support/ai.l0ng.openidea"
    if sys.platform == "win32":
        return Path(os.environ["APPDATA"]) / "ai.l0ng.openidea"
    return Path(os.environ.get("XDG_CONFIG_HOME", Path.home() / ".config")) / "ai.l0ng.openidea"


def atomic_write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.is_symlink():
        raise ValueError(f"Refusing to replace symlink: {path}")
    mode = stat.S_IMODE(path.stat().st_mode) if path.exists() else 0o600
    fd, temporary = tempfile.mkstemp(prefix=".shopware6-", dir=path.parent)
    try:
        with os.fdopen(fd, "wb") as stream:
            stream.write(data)
        os.chmod(temporary, mode)
        os.replace(temporary, path)
    finally:
        Path(temporary).unlink(missing_ok=True)


def target_asset():
    system = {"Darwin": "darwin", "Linux": "linux", "Windows": "windows"}.get(platform.system())
    machine = platform.machine().lower()
    arch = {"arm64": "arm64", "aarch64": "arm64", "x86_64": "amd64", "amd64": "amd64"}.get(machine)
    name = f"shopware-lsp_{UPSTREAM['serverVersion']}_{system}_{arch}.zip"
    if name not in UPSTREAM["serverChecksums"]:
        raise ValueError(f"No pinned server for {platform.system()}/{machine}. Supply --server /path/to/shopware-lsp")
    return name


def download_server(config_dir):
    asset = target_asset()
    version = UPSTREAM["serverVersion"]
    # This cache is intentionally kept on uninstall. It has no effect without
    # the language definitions; another OpenIDEA profile may still use it.
    destination = config_dir / "tools/shopware-lsp" / version
    executable = destination / ("shopware-lsp.exe" if sys.platform == "win32" else "shopware-lsp")
    archive_path = destination / asset
    expected = UPSTREAM["serverChecksums"][asset]
    if archive_path.exists():
        archive = archive_path.read_bytes()
    else:
        url = f"https://github.com/shopware/shopware-lsp/releases/download/{version}/{asset}"
        print(f"Downloading {asset}")
        request = urllib.request.Request(url, headers={"User-Agent": "sidworks-openidea-shopware6/0.1.0"})
        with urllib.request.urlopen(request, timeout=90) as response:
            archive = response.read(150 * 1024 * 1024 + 1)
        if len(archive) > 150 * 1024 * 1024:
            raise ValueError("Server archive exceeds size limit")
    if digest(archive) != expected:
        raise ValueError(f"Checksum mismatch for {asset}; no executable was installed")
    with zipfile.ZipFile(io.BytesIO(archive)) as bundle:
        member = bundle.getinfo(executable.name)
        if member.file_size > 100 * 1024 * 1024:
            raise ValueError("Server executable exceeds size limit")
        binary = bundle.read(member)
    # Extract only the expected binary; never extract archive paths.
    atomic_write(executable, binary)
    executable.chmod(0o755)
    atomic_write(archive_path, archive)
    return executable.resolve()


def augment(source, executable, profile):
    parsed = tomllib.loads(source.decode("utf-8"))
    if any(s.get("name") == "shopware-lsp" for s in parsed.get("language-servers", [])):
        raise ValueError("A shopware-lsp definition already exists; keep it or remove it manually before setup")
    block = f'''
{MARKER}
[[language-servers]]
name = "shopware-lsp"
command = {json.dumps(str(executable), ensure_ascii=False)}
args = []
root-markers = [".config/shopware/lsp.yaml", "composer.json", "manifest.xml", "config/bundles.php"]
require-root-marker = true
install-hint = "Run the Shopware 6 OpenIDEA Plugin scripts/setup.py install command"

[language-servers.initialization-options]
allowUnsupportedProject = false

[language-servers.initialization-options.shopwareClient]
protocolVersion = 1
presentationProfile = "{profile}"
supportedCommands = []
'''
    result = source.rstrip() + b"\n" + block.encode("utf-8")
    tomllib.loads(result.decode("utf-8"))
    return result


def load_state(config_dir):
    path = config_dir / STATE
    if not path.exists():
        return None
    state = json.loads(path.read_text())
    if state.get("version") != 1:
        raise ValueError("Unknown setup state format")
    allowed = {f"{language}.toml" for language in UPSTREAM["languages"]}
    if not set(state["files"]).issubset(allowed):
        raise ValueError("Invalid paths in setup state")
    return state


def ensure_unchanged(config_dir, state):
    for name, record in state["files"].items():
        path = config_dir / "languages" / name
        if path.is_symlink() or not path.is_file() or digest(path.read_bytes()) != record["installedSha256"]:
            raise ValueError(f"{path} changed after setup. Save those changes and restore the installed version before retrying. Original bytes are backed up in {config_dir / STATE}")


def install(config_dir, server=None, profile="framework"):
    state = load_state(config_dir)
    if state:
        ensure_unchanged(config_dir, state)
        if profile != state["profile"] or (server and str(Path(server).resolve()) != state["server"]):
            raise ValueError("Setup is already installed with other options. Uninstall first, then reinstall")
        print("Shopware language support is already installed")
        return
    # Preflight every definition before downloading or changing anything.
    originals = {}
    for language in UPSTREAM["languages"]:
        path = config_dir / "languages" / f"{language}.toml"
        if path.is_symlink():
            raise ValueError(f"Refusing symlink: {path}")
        original = path.read_bytes() if path.exists() else None
        source = original if original is not None else (ROOT / "compat/languages" / path.name).read_bytes()
        if tomllib.loads(source.decode("utf-8")).get("id") != language:
            raise ValueError(f"Language ID does not match {path}")
        augment(source, Path("/preflight/shopware-lsp"), profile)
        originals[path.name] = (original, source)
    executable = Path(server).expanduser().resolve(strict=True) if server else download_server(config_dir)
    if not executable.is_file() or (os.name != "nt" and not os.access(executable, os.X_OK)):
        raise ValueError(f"Server is not executable: {executable}")
    records, generated = {}, {}
    for name, (original, source) in originals.items():
        generated[name] = augment(source, executable, profile)
        records[name] = {"original": base64.b64encode(original).decode() if original is not None else None,
                         "installedSha256": digest(generated[name])}
    state = {"version": 1, "server": str(executable), "profile": profile, "files": records}
    # Save recovery information before writing language files.
    atomic_write(config_dir / STATE, (json.dumps(state, indent=2) + "\n").encode())
    written = []
    try:
        for name, content in generated.items():
            path = config_dir / "languages" / name
            atomic_write(path, content)
            written.append(path)
    except Exception:
        for path in reversed(written):
            original = originals[path.name][0]
            if original is None:
                path.unlink()
            else:
                atomic_write(path, original)
        (config_dir / STATE).unlink()
        raise
    print(f"Installed Shopware LSP into {len(records)} language definitions at {config_dir}")
    plugin = tomllib.loads((ROOT / "plugin.toml").read_text())
    print(f"Restart OpenIDEA, install dist/{plugin['id']}-{plugin['version']}-manual.oiplugin and review its permissions.")


def uninstall(config_dir):
    state = load_state(config_dir)
    if not state:
        print("No managed Shopware language installation found")
        return
    # Refuse the whole operation before restoring anything if a user edited a file.
    ensure_unchanged(config_dir, state)
    for name, record in state["files"].items():
        path = config_dir / "languages" / name
        if record["original"] is None:
            path.unlink()
        else:
            atomic_write(path, base64.b64decode(record["original"], validate=True))
    (config_dir / STATE).unlink()
    print("Restored original language definitions. Restart OpenIDEA; remove the plugin in Settings > Plugins.")


def doctor(config_dir):
    state = load_state(config_dir)
    if not state:
        raise ValueError("Language adapter is not installed. Run scripts/setup.py install")
    ensure_unchanged(config_dir, state)
    server = Path(state["server"])
    if not server.is_file() or (os.name != "nt" and not os.access(server, os.X_OK)):
        raise ValueError(f"Server is missing or not executable: {server}")
    for name in state["files"]:
        definition = tomllib.loads((config_dir / "languages" / name).read_text())
        matches = [s for s in definition.get("language-servers", []) if s["name"] == "shopware-lsp"]
        if len(matches) != 1 or matches[0]["command"] != str(server):
            raise ValueError(f"Invalid server registration in {name}")
    print(f"OK: {len(state['files'])} language definitions; profile={state['profile']}; server={server}")
    print("OpenIDEA must be restarted after setup. Open a supported project file to start the server.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["install", "uninstall", "doctor"])
    parser.add_argument("--config-dir", type=Path, help="Exact OpenIDEA configuration directory (including ai.l0ng.openidea)")
    parser.add_argument("--server", help="Use an existing executable instead of downloading the pinned release")
    parser.add_argument("--profile", choices=["framework", "full"], default="framework")
    args = parser.parse_args()
    config_dir = (args.config_dir or default_config_dir()).expanduser().resolve()
    try:
        if args.action == "install":
            install(config_dir, args.server, args.profile)
        elif args.action == "uninstall":
            uninstall(config_dir)
        else:
            doctor(config_dir)
    except (ValueError, OSError, KeyError, zipfile.BadZipFile) as error:
        parser.exit(1, f"Setup failed: {error}\n")


if __name__ == "__main__":
    main()
