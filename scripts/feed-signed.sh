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

minisign=${MINISIGN2:-minisign}

# The app believes SLH-DSA alone, and minisign -V would accept an Ed25519 signature too.
if [ "$(sed -n 2p "$sig" | cut -c1-2)" != "U0" ]; then
  echo "::error::$(basename "$sig") is not an SLH-DSA signature, so no copy would believe it" >&2
  exit 1
fi

if ! said=$("$minisign" -V -P "$key" -m "$file" -x "$sig" 2>&1); then
  echo "::error::$name does not verify against the feed key every copy carries" >&2
  exit 1
fi
comment=$(printf '%s\n' "$said" | sed -n 's/^Trusted comment: //p')
words=" $comment "
if [[ "$words" != *" file:$name "* ]] || [[ "$words" != *" tabear "* ]]; then
  echo "::error::$(basename "$sig") verifies but names «$comment», not file:$name and tabear" >&2
  exit 1
fi
echo "$name is signed: $comment"
