#!/usr/bin/env python3
"""Optionally configure GitHub repository metadata with the gh CLI."""

import argparse
import json
import shutil
import subprocess
import sys

parser = argparse.ArgumentParser()
parser.add_argument("--description", default="Jalali (Solar Hijri) calendar package for Laravel Rust")
parser.add_argument("--dry-run", action="store_true")
args = parser.parse_args()

if shutil.which("gh") is None:
    print("gh CLI not found; skipping GitHub configuration.")
    sys.exit(0)

subprocess.run(["gh", "repo", "edit", "--description", args.description], check=not args.dry_run)
print(json.dumps({"description": args.description}))
