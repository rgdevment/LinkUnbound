#!/usr/bin/env bash
set -euo pipefail

if [ $# -ne 5 ]; then
  echo "usage: feed.sh <version> <the release's download url> <the release's page> <the directory with the .sig files> <macOS required: true|false>" >&2
  exit 2
fi
v=$1
base=${2%/}
notes=$3
signatures=$4
macos=$5

platforms='{}'
put() {
  local key=$1 file=$2 need=$3 signature
  signature=$(cat "$signatures/$file.sig" 2> /dev/null || true)
  if [ -z "$signature" ]; then
    if [ "$need" = required ]; then
      echo "::error::no updater signature for $file, so $key would not be offered $v" >&2
      exit 1
    fi
    return 0
  fi
  platforms=$(jq --arg k "$key" --arg u "$base/$file" --arg s "$signature" \
    '. + {($k): {url: $u, signature: $s}}' <<< "$platforms")
}

put windows-x86_64 "tabear-update-$v-windows-x86_64.exe" required
mac=optional
[ "$macos" = true ] && mac=required
put darwin-aarch64 "tabear-$v-macos-aarch64.app.tar.gz" "$mac"
put darwin-x86_64 "tabear-$v-macos-x86_64.app.tar.gz" "$mac"
# The updater asks for linux-{arch}-{deb|rpm} before linux-{arch}, so each copy gets the format it came in.
for arch in x86_64 aarch64; do
  for format in deb rpm; do
    put "linux-$arch-$format" "tabear-update-$v-linux-$arch.$format" required
  done
done

jq -n --arg v "$v" --arg n "$notes" --argjson p "$platforms" '{version: $v, notes: $n, platforms: $p}'
