#!/usr/bin/env bash
set -euo pipefail

export PKG=rgdevment.LinkUnbound
export INSTALLERS='^tabear-installer-.*-windows-x86_64\.exe$'
export KOMAC_FORK_OWNER=rgdevment-bot
export FORCE_HYPERLINK=0
export NO_COLOR=1
readonly MANIFESTS=manifests/r/rgdevment/LinkUnbound
readonly KOMAC=2.16.0
readonly KOMAC_SHA256=7d2707fa6210f2789a3702de49fbd150b736dbf426ee0b9bc8e098736f9fd82d
readonly KEEP=5
readonly MOST_PER_RELEASE=2

fail() {
  echo "::error::$1"
  exit 1
}

gate() {
  if [ -z "${WINGET_TOKEN:-}" ]; then
    fail "WINGET_PUBLISH is on and there is no winget token, so this release would quietly never reach winget-pkgs. Set the secret or turn the switch off."
  fi
  if [[ ! "$GITHUB_REF" =~ ^refs/tags/v([0-9]+\.[0-9]+\.[0-9]+)$ ]]; then
    fail "$GITHUB_REF is not the tag of a final version: run it with --ref vX.Y.Z"
  fi
  local version="${BASH_REMATCH[1]}" state
  if ! state=$(gh api "repos/$GITHUB_REPOSITORY/releases/tags/$GITHUB_REF_NAME" --jq '"\(.draft) \(.prerelease)"'); then
    fail "$GITHUB_REF_NAME has no GitHub release to take the installer from"
  fi
  if [ "$state" != "false false" ]; then
    fail "the release of $GITHUB_REF_NAME is a draft or a pre-release, and winget only gets final versions"
  fi

  echo "version=$version" >> "$GITHUB_OUTPUT"
  echo "go=yes" >> "$GITHUB_OUTPUT"
}

komac_at_its_pin() {
  local tarball="komac-$KOMAC-x86_64-unknown-linux-gnu.tar.gz"
  curl -fsSL --retry 3 -o "$RUNNER_TEMP/$tarball" \
    "https://github.com/russellbanks/Komac/releases/download/v$KOMAC/$tarball"
  echo "$KOMAC_SHA256  $RUNNER_TEMP/$tarball" | sha256sum -c -
  mkdir -p "$RUNNER_TEMP/komac"
  tar -xzf "$RUNNER_TEMP/$tarball" -C "$RUNNER_TEMP/komac" komac
  echo "$RUNNER_TEMP/komac" >> "$GITHUB_PATH"
}

manifests() {
  local urls on_its_way out
  mapfile -t urls < <(gh api "repos/$GITHUB_REPOSITORY/releases/tags/$GITHUB_REF_NAME" \
    --jq '.assets[] | select(.name | test(env.INSTALLERS)) | .browser_download_url')
  if [ "${#urls[@]}" -eq 0 ]; then
    fail "no asset of $GITHUB_REF_NAME matches $INSTALLERS"
  fi

  if ! komac list-versions "$PKG" > /dev/null; then
    fail "$PKG is not in winget-pkgs, so there is nothing to add a version to"
  fi

  if ! on_its_way=$(gh api -X GET search/issues \
    -f q="repo:microsoft/winget-pkgs is:pr in:title $PKG $VERSION" \
    --jq '.items[] | select(.state == "open" or .pull_request.merged_at != null) | .title
      | select(startswith("Remove version: ") | not) | split(" ")
      | select(any(. == env.PKG) and any(. == env.VERSION))'); then
    echo "::warning::GitHub search did not answer, so only the published versions were checked"
    on_its_way=""
  fi
  if komac list-versions "$PKG" --json | jq -e --arg v "$VERSION" 'any(.[]; . == $v)' > /dev/null \
    || [ -n "$on_its_way" ]; then
    echo "::notice::$PKG $VERSION is already in winget-pkgs or on its way there; nothing to send"
    echo "send=no" >> "$GITHUB_OUTPUT"
    return 0
  fi

  out="$RUNNER_TEMP/winget"
  rm -rf "$out"
  komac update "$PKG" --version "$VERSION" --urls "${urls[@]}" --dry-run --output "$out"
  echo "out=$out" >> "$GITHUB_OUTPUT"
  echo "dir=$out/$MANIFESTS/$VERSION" >> "$GITHUB_OUTPUT"
  echo "send=yes" >> "$GITHUB_OUTPUT"
}

preview_shows_every_manifest() {
  local preview=$1 dir=$2 files shown
  files=$(find "$dir" -name '*.yaml' | wc -l)
  shown=$(grep -c '^ManifestType:' "$preview" || true)
  if [ "$shown" -ne "$files" ] || ! grep -qx 'PackageName: tabear' "$preview"; then
    fail "komac read $shown of the $files manifests, or lost the tabear name, so nothing was sent"
  fi
}

submit() {
  local preview="$RUNNER_TEMP/winget-preview.txt"
  # komac prints the manifests with CRLF endings, and grep -x never matches a line that keeps its CR.
  komac submit "$OUT" --dry-run | tr -d '\r' | tee "$preview"
  preview_shows_every_manifest "$preview" "$VERSION_DIR"

  komac sync-fork
  komac submit "$OUT" --yes
}

retire() {
  local removals_open published old keep one
  if ! removals_open=$(gh api -X GET search/issues \
    -f q="repo:microsoft/winget-pkgs is:pr is:open in:title \"Remove version\" $PKG" \
    --jq '.items[].title | select(startswith("Remove version: ")) | split(" ")
      | select(any(. == env.PKG)) | last'); then
    echo "::warning::GitHub search did not answer, so no version is retired this time"
    return 0
  fi

  mapfile -t published < <(komac list-versions "$PKG" --json | jq -r '.[]')
  keep=$((KEEP - 1))
  printf '%s\n' "${published[@]}" | grep -qxF "$VERSION" && keep=$KEEP
  mapfile -t old < <(printf '%s\n' "${published[@]}" | head -n "-$keep" \
    | grep -vxF -f <(printf '%s\n' "$removals_open") | head -n "$MOST_PER_RELEASE" || true)

  [ "${#old[@]}" -eq 0 ] || komac sync-fork
  for one in "${old[@]}"; do
    [ -n "$one" ] || continue
    # winget-pkgs compares versions as text and holds the removal of the one that sorts last.
    if [ "$one" = "$(printf '%s\n' "${published[@]}" | LC_ALL=C sort | tail -n 1)" ]; then
      echo "::notice::$PKG $one stays: winget-pkgs would read its removal as the highest version leaving"
      continue
    fi
    mapfile -t published < <(printf '%s\n' "${published[@]}" | grep -vxF "$one")
    komac remove "$PKG" --version "$one" \
      --reason "This version is older than the $KEEP the publisher keeps in winget." --submit \
      || echo "::warning::could not open the removal of $PKG $one; the next release tries again"
  done
  komac cleanup --only-merged || echo "::warning::komac could not clean up the merged branches of the fork"
}

case "${1:-}" in
  gate) gate ;;
  komac) komac_at_its_pin ;;
  manifests) manifests ;;
  submit) submit ;;
  retire) retire ;;
  *)
    echo "usage: bash scripts/winget.sh gate|komac|manifests|submit|retire" >&2
    exit 2
    ;;
esac
