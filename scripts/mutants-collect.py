#!/usr/bin/env python3
"""The newest artifact of every sweep shard from the last week, laid out where the score reads them."""

from __future__ import annotations

import datetime as dt
import io
import json
import os
import re
import stat
import subprocess
import sys
import zipfile
from pathlib import Path

SHARD = re.compile(r"^mutants-(core|(shell|settings|mac|mac-elsewhere|window)-[0-9]+)$")


def gh_pages(endpoint: str) -> list[dict]:
    res = subprocess.run(
        ["gh", "api", "--paginate", "--slurp", endpoint], capture_output=True, text=True, check=True
    )
    pages = json.loads(res.stdout)
    return pages if isinstance(pages, list) else [pages]


def gh_bytes(endpoint: str) -> bytes:
    return subprocess.run(["gh", "api", endpoint], capture_output=True, check=True).stdout


def extract(zf: zipfile.ZipFile, dest: Path) -> None:
    root = dest.resolve()
    for info in zf.infolist():
        if stat.S_ISLNK(info.external_attr >> 16):
            raise ValueError(f"a link in an artifact: {info.filename}")
        target = (root / info.filename).resolve()
        if not target.is_relative_to(root):
            raise ValueError(f"a path that leaves the artifact: {info.filename}")
        if info.is_dir():
            target.mkdir(parents=True, exist_ok=True)
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        with zf.open(info) as src, target.open("wb") as out:
            out.write(src.read())


def main() -> int:
    repo = os.environ["GH_REPO"]
    branch = os.environ.get("BRANCH", "main")
    days = int(os.environ.get("MAX_AGE_DAYS", "7"))
    since = dt.datetime.now(dt.timezone.utc) - dt.timedelta(days=days)

    runs = [
        run
        for page in gh_pages(
            f"repos/{repo}/actions/workflows/mutants-sweep.yml/runs?branch={branch}&status=completed&per_page=50"
        )
        for run in page.get("workflow_runs", [])
    ]
    runs.sort(key=lambda run: run["created_at"], reverse=True)

    picked: dict[str, int] = {}
    for run in runs:
        if dt.datetime.fromisoformat(run["created_at"].replace("Z", "+00:00")) < since:
            break
        if run.get("conclusion") == "cancelled":
            continue
        for page in gh_pages(f"repos/{repo}/actions/runs/{run['id']}/artifacts?per_page=100"):
            for artifact in page.get("artifacts", []):
                name = artifact.get("name", "")
                if artifact.get("expired") or not SHARD.match(name) or name in picked:
                    continue
                picked[name] = artifact["id"]

    for name, artifact in sorted(picked.items()):
        dest = Path("window" if name.startswith("mutants-window-") else "crates") / name
        dest.mkdir(parents=True, exist_ok=True)
        with zipfile.ZipFile(io.BytesIO(gh_bytes(f"repos/{repo}/actions/artifacts/{artifact}/zip"))) as zf:
            extract(zf, dest)
        print(f"{name}: artifact {artifact}")

    print(f"{len(picked)} shard(s) from the last {days} days")
    return 0


if __name__ == "__main__":
    sys.exit(main())
