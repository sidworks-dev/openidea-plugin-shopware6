#!/usr/bin/env python3
"""Exercise the real upstream server using the initialization options we install."""
import argparse
import json
from pathlib import Path
import queue
import shutil
import subprocess
import tempfile
import threading
import time

ROOT = Path(__file__).resolve().parents[1]


class Client:
    def __init__(self, server, root, stderr):
        self.process = subprocess.Popen([str(server), "-root", str(root)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=stderr)
        self.messages = queue.Queue()
        self.sequence = 0
        self.notifications = []
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        try:
            while True:
                headers = {}
                while True:
                    line = self.process.stdout.readline()
                    if not line:
                        raise EOFError("Server closed stdout")
                    if line in (b"\r\n", b"\n"):
                        break
                    name, value = line.decode().split(":", 1)
                    headers[name.lower()] = value.strip()
                size = int(headers["content-length"])
                data = self.process.stdout.read(size)
                self.messages.put(json.loads(data))
        except Exception as error:
            self.messages.put(error)

    def send(self, message):
        data = json.dumps({"jsonrpc": "2.0", **message}).encode()
        self.process.stdin.write(f"Content-Length: {len(data)}\r\n\r\n".encode() + data)
        self.process.stdin.flush()

    def notify(self, method, params):
        self.send({"method": method, "params": params})

    def request(self, method, params, timeout=60):
        self.sequence += 1
        identifier = self.sequence
        self.send({"id": identifier, "method": method, "params": params})
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            message = self.messages.get(timeout=max(0.01, deadline - time.monotonic()))
            if isinstance(message, Exception):
                raise message
            if "method" in message:
                if "id" in message:
                    if message["method"] == "workspace/configuration":
                        result = [{} for _ in message.get("params", {}).get("items", [])]
                    elif message["method"] == "workspace/applyEdit":
                        result = {"applied": False, "failureReason": "Smoke test does not write server edits"}
                    else:
                        result = None
                    self.send({"id": message["id"], "result": result})
                else:
                    self.notifications.append(message)
            elif message.get("id") == identifier:
                if "error" in message:
                    raise RuntimeError(f"{method}: {message['error']}")
                return message.get("result")
        raise TimeoutError(method)

    def close(self):
        try:
            self.request("shutdown", None, timeout=5)
            self.notify("exit", None)
            self.process.wait(timeout=5)
        finally:
            if self.process.poll() is None:
                self.process.kill()
                self.process.wait()


def run(server):
    with tempfile.TemporaryDirectory(prefix="shopware-smoke-") as temporary, tempfile.TemporaryFile() as stderr:
        root = Path(temporary) / "project"
        shutil.copytree(ROOT / "tests/fixtures/shopware6", root)
        upstream = root / "vendor/shopware/storefront/Resources/views/storefront/layout/header.html.twig"
        upstream.parent.mkdir(parents=True)
        upstream.write_text("{% block header_demo %}Original header{% endblock %}\n")
        client = Client(server, root, stderr)
        try:
            result = client.request("initialize", {
                "processId": None, "rootUri": root.as_uri(),
                "workspaceFolders": [{"uri": root.as_uri(), "name": "fixture"}],
                "capabilities": {"general": {"positionEncodings": ["utf-16"]}, "workspace": {"configuration": True}},
                "initializationOptions": {"allowUnsupportedProject": False, "shopwareClient": {
                    "protocolVersion": 1, "presentationProfile": "framework", "supportedCommands": []}},
            })
            integration = result["capabilities"]["experimental"]["shopwareLSP"]
            assert integration["active"] is True, integration
            assert integration["protocolVersion"] == 1, integration
            client.notify("initialized", {})
            catalog = client.request("shopware/integration/catalog", None)
            assert catalog["protocolVersion"] == 1
            assert any(s["kind"] == "plugin" for s in catalog["scaffolds"])
            # Requests can arrive before the first index completes; poll a useful
            # result with a bounded deadline instead of assuming a fixed startup time.
            deadline = time.monotonic() + 60
            while True:
                snippets = client.request("shopware/snippet/storefront/all", None)
                routes = client.request("shopware/symfony/analytics/routes", {})
                if any(s["key"] == "demo.title" for s in (snippets or [])) and any(r["name"] == "frontend.demo.page" for r in (routes or [])):
                    break
                if time.monotonic() > deadline:
                    raise AssertionError(f"Fixture was not indexed: snippets={snippets}, routes={routes}")
                time.sleep(0.2)
            extensions = client.request("shopware/extension/all", None)
            assert any(e["Name"] == "DemoPlugin" and e["Type"] == 0 for e in extensions), extensions
            services = client.request("shopware/symfony/analytics/services/locate", {"identifier": "Demo\\Controller\\DemoController"})
            assert services and services[0]["definitions"], services
            document = root / "src/Resources/views/storefront/page/demo.html.twig"
            source = document.read_text()
            client.notify("textDocument/didOpen", {"textDocument": {"uri": document.as_uri(), "languageId": "twig", "version": 1, "text": source}})
            line = source.splitlines()[1]
            definitions = client.request("textDocument/definition", {"textDocument": {"uri": document.as_uri()}, "position": {"line": 1, "character": line.index("frontend.demo.page") + 3}})
            assert definitions, "Twig route navigation returned no definitions"
            completion = client.request("textDocument/completion", {"textDocument": {"uri": document.as_uri()}, "position": {"line": 1, "character": line.index("demo.title") + len("demo.")}})
            items = completion.get("items", []) if isinstance(completion, dict) else (completion or [])
            assert any("demo.title" in item.get("label", "") for item in items), completion
            scaffold = client.request("shopware/scaffold/create", {"kind": "system-config", "directoryUri": (root / "src/Resources/config").as_uri(), "name": "configuration"})
            assert scaffold.get("edit"), scaffold
            assert not (root / "src/Resources/config/config.xml").exists(), "Scaffold must only return a preview edit"
            override = client.request("shopware/twig/extendBlock", {"textUri": upstream.as_uri(), "blockName": "header_demo", "extension": "DemoPlugin"})
            assert override.get("edit"), override
            assert not (root / "src/Resources/views/storefront/layout/header.html.twig").exists(), "Block override must only return a preview edit"
            print(f"PASS: protocol 1, {len(catalog['scaffolds'])} scaffolds, snippets, routes, services, extensions, Twig completion/navigation, scaffold and block override previews")
        except Exception:
            stderr.seek(0)
            print(stderr.read().decode(errors="replace")[-12000:])
            raise
        finally:
            client.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--server", required=True, type=Path)
    run(parser.parse_args().server.resolve())
