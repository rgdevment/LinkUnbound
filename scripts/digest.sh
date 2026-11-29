#!/usr/bin/env bash
set -euo pipefail

if [ $# -eq 0 ]; then
  echo "usage: digest.sh <file or folder>..." >&2
  exit 2
fi

sum() {
  if command -v sha256sum > /dev/null; then
    sha256sum | cut -d' ' -f1
  else
    shasum -a 256 | cut -d' ' -f1
  fi
}

find "$@" -type f -print0 | LC_ALL=C sort -z | while IFS= read -r -d '' file; do
  printf '%s %s\n' "$(sum < "$file")" "$file"
done | sum
