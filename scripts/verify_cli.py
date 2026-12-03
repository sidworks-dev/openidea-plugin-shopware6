#!/usr/bin/env python3
"""Verify the pinned official OpenIDEA validator before executing it."""
import hashlib
from pathlib import Path
import sys

EXPECTED = "b4f8224e398bbc71ac97ffd3a4eaa294b2586523ca100d50906a53c24bee1858"
if hashlib.sha256(Path(sys.argv[1]).read_bytes()).hexdigest() != EXPECTED:
    sys.exit("OpenIDEA CLI checksum mismatch")
print("Official OpenIDEA v0.1.57 CLI checksum verified")
