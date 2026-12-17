#!/usr/bin/env bash
set -euo pipefail

if [ $# -ne 3 ]; then
  echo "usage: feed-signed.sh <feed file> <its .sig> <minisign public key, the base64 line>" >&2
  exit 2
fi
file=$1
sig=$2
key=$3
name=$(basename "$file")

# The app verifies prehashed signatures only, and minisign -V would accept a legacy one.
if [ "$(sed -n 2p "$sig" | cut -c1-2)" != "RU" ]; then
  echo "::error::$name.sig is not a prehashed minisign signature, so no copy would believe it" >&2
  exit 1
fi

if ! said=$(minisign -V -P "$key" -m "$file" -x "$sig" 2>&1); then
  echo "::error::$name does not verify against the feed key every copy carries" >&2
  exit 1
fi
comment=$(printf '%s\n' "$said" | sed -n 's/^Trusted comment: //p')
words=" $comment "
if [[ "$words" != *" file:$name "* ]] || [[ "$words" != *" tabear "* ]]; then
  echo "::error::$name.sig verifies but names «$comment», not file:$name and tabear" >&2
  exit 1
fi
echo "$name is signed: $comment"
