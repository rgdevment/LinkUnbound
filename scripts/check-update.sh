#!/usr/bin/env bash
set -euo pipefail

if [ $# -lt 4 ] || [ $# -gt 5 ]; then
  echo "usage: check-update.sh <channel.json> <version> <minisign public key> <the release's download url> [the directory holding the files, instead of fetching them]" >&2
  exit 2
fi
channel=$1
v=$2
key=$3
base=${4%/}/
here=$(cd "$(dirname "$0")" && pwd)
from=${5:-}
[ -z "$from" ] || from=$(cd "$from" && pwd)
conf=$here/../app/src-tauri/tauri.conf.json

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

said=$(jq -r .version "$channel")
if [ "$said" != "$v" ]; then
  echo "::error::the channel says «$said», this release is $v"
  exit 1
fi

for os in windows-x86_64 linux-x86_64-deb linux-aarch64-deb linux-x86_64-rpm linux-aarch64-rpm; do
  if ! jq -e --arg os "$os" '.platforms[$os].url and .platforms[$os].signature' "$channel" > /dev/null; then
    echo "::error::the channel offers nothing to $os"
    exit 1
  fi
done

for os in $(jq -r '.platforms | keys[]' "$channel"); do
  url=$(jq -r --arg os "$os" '.platforms[$os].url' "$channel")
  jq -r --arg os "$os" '.platforms[$os].signature' "$channel" | base64 -d > "$work/one.sig"

  case "$url" in
    "$base"*) ;;
    *)
      echo "::error::$os points at $url, which is not the v$v release"
      exit 1
      ;;
  esac
  name=${url##*/}
  one=$work/$name

  if [ -n "$from" ]; then
    if [ ! -s "$from/$name" ]; then
      echo "::error::$os is offered $name, which this run did not build"
      exit 1
    fi
    cp "$from/$name" "$one"
  else
    curl -fsSL --retry 5 --retry-all-errors --retry-delay 3 -o "$one" "$url"
  fi

  if ! signed=$(bash "$here/signed-version.sh" "$one" "$work/one.sig" "$key"); then
    echo "::error::$os does not verify against the key this build ships"
    exit 1
  fi
  if [ "$signed" != "${v%%+*}" ]; then
    echo "::error::$os verifies but is signed for «${signed:-no version}», not $v"
    exit 1
  fi

  if [[ "$os" =~ ^linux-(x86_64|aarch64)-(deb|rpm)$ ]]; then
    arch=${BASH_REMATCH[1]}
    format=${BASH_REMATCH[2]}
    if [ "$name" != "tabear-update-$v-linux-$arch.$format" ]; then
      echo "::error::$os is offered $name"
      exit 1
    fi
    if [ "$format" = deb ]; then
      built=$(dpkg-deb --field "$one" Architecture)
      want=amd64
      [ "$arch" = aarch64 ] && want=arm64
    else
      built=$(rpm -qp --queryformat '%{ARCH}' "$one" 2> /dev/null)
      want=$arch
    fi
    if [ "$built" != "$want" ]; then
      echo "::error::$os is offered a package built for «$built»"
      exit 1
    fi
    bash "$here/check-linux-packages.sh" "$one" "$conf" "$v"
  fi
  rm -f "$one"
  echo "$os verifies, signed for $v"
done
