#!/usr/bin/env python3
"""Reproduce the fork without modifying Omarchy. Refuse partial or fuzzy patches."""
from pathlib import Path
import argparse
import subprocess

root = Path(__file__).resolve().parent.parent
base = root / "upstream/Workspaces.qml"
widget = root / "Workspaces.qml"
patch = root / "patches/workspaces.patch"
parser = argparse.ArgumentParser()
parser.add_argument("source", type=Path, nargs="?", default=base)
parser.add_argument("--check", action="store_true")
args = parser.parse_args()
source = args.source.read_bytes()
if len(source) > 256 * 1024 or not source.startswith(b"import QtQuick"):
    raise SystemExit("Unexpected upstream workspace widget")
result = subprocess.run(
    ["patch", "--silent", "--batch", "--forward", "--fuzz=0", "--reject-file=-",
     "--output=-", str(args.source.resolve())], input=patch.read_bytes(), stdout=subprocess.PIPE)
if result.returncode:
    raise SystemExit("Workspace patch conflicts with upstream. Review the changes manually.")
if args.check:
    if source != base.read_bytes() or result.stdout != widget.read_bytes():
        raise SystemExit("Workspace source or generated widget differs. Review and run scripts/sync.py.")
else:
    base.write_bytes(source)
    widget.write_bytes(result.stdout)
