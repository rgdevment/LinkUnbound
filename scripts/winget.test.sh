#!/usr/bin/env bash
set -uo pipefail

cd "$(dirname "$0")/.." || exit 2

status=0
root=$(pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

pass() { printf 'ok %s\n' "$1"; }
flunk() { printf 'x  %s: %s\n' "$1" "$2"; status=1; }

stub_tools() {
  mkdir -p "$T/bin"
  cat > "$T/bin/gh" <<'STUB'
#!/usr/bin/env bash
echo "gh $*" >> "$T/gh.log"
case "$*" in
  *search/issues*) printf '%s' "${GH_SEARCH_OUT:-}"; exit "${GH_SEARCH_RC:-0}" ;;
esac
printf '%s' "${GH_OUT:-}"
exit "${GH_RC:-0}"
STUB
  cat > "$T/bin/komac" <<'STUB'
#!/usr/bin/env bash
echo "komac $*" >> "$T/komac.log"
case "$1" in
  list-versions)
    case "$*" in *--json*) printf '%s' "${KOMAC_JSON:-[]}" ;; esac ;;
  submit)
    case "$*" in *--dry-run*) cat "$T/preview.in" ;; esac ;;
esac
exit "${KOMAC_RC:-0}"
STUB
  chmod +x "$T/bin/gh" "$T/bin/komac"
}

preview() {
  local manifests=$1 name=$2 i
  : > "$T/preview.in"
  for ((i = 0; i < manifests; i++)); do
    printf 'PackageIdentifier: rgdevment.LinkUnbound\r\nManifestType: installer\r\n' >> "$T/preview.in"
  done
  printf 'PackageName: %s\r\n' "$name" >> "$T/preview.in"
}

# usage: run_case <cmd> [VAR=value ...]; leaves $T, $rc and $T/out for the assertions
run_case() {
  local cmd=$1
  shift
  T=$(mktemp -d -p "$work")
  stub_tools
  mkdir -p "$T/tmp" "$T/versions"
  : > "$T/output"
  : > "$T/gh.log"
  : > "$T/komac.log"
  (
    export T PATH="$T/bin:$PATH" GITHUB_OUTPUT="$T/output" RUNNER_TEMP="$T/tmp"
    export GITHUB_REPOSITORY=owner/repo GITHUB_REF=refs/tags/v2.16.0 GITHUB_REF_NAME=v2.16.0
    export WINGET_TOKEN=secret VERSION=2.16.0 OUT="$T/out-dir" VERSION_DIR="$T/versions"
    for kv in "$@"; do export "${kv?}"; done
    bash "$root/scripts/winget.sh" "$cmd"
  ) > "$T/out" 2>&1
  rc=$?
}

expect_rc() { [ "$rc" -eq "$2" ] && pass "$1" || flunk "$1" "exit $rc, wanted $2"; }
expect_in() { grep -qF -- "$3" "$2" && pass "$1" || flunk "$1" "'$3' not in $2"; }
expect_not_in() { grep -qF -- "$3" "$2" && flunk "$1" "'$3' found in $2" || pass "$1"; }
expect_empty() { [ ! -s "$2" ] && pass "$1" || flunk "$1" "$2 is not empty"; }

three_manifests() { touch "$T/versions/a.installer.yaml" "$T/versions/a.locale.en-US.yaml" "$T/versions/a.yaml"; }

gate_without_a_token_stops() {
  run_case gate WINGET_TOKEN=
  expect_rc "gate without a token exits 1" 1
  expect_in "gate without a token says winget token" "$T/out" "::error::"
  expect_in "gate without a token names the token" "$T/out" "winget token"
  expect_empty "gate without a token never calls gh" "$T/gh.log"
}

gate_refuses_what_is_not_a_final_tag() {
  run_case gate GITHUB_REF=refs/heads/main
  expect_rc "gate on a branch exits 1" 1
  expect_empty "gate on a branch lets nothing go" "$T/output"
  run_case gate GITHUB_REF=refs/tags/v1.2.3-beta.1
  expect_rc "gate on a beta tag exits 1" 1
  expect_empty "gate on a beta tag lets nothing go" "$T/output"
}

gate_refuses_a_release_it_cannot_use() {
  run_case gate GH_RC=1
  expect_rc "gate with no release exits 1" 1
  expect_in "gate with no release says so" "$T/out" "has no GitHub release"
  expect_empty "gate with no release lets nothing go" "$T/output"
  run_case gate GH_OUT="true false"
  expect_rc "gate on a draft exits 1" 1
  expect_empty "gate on a draft lets nothing go" "$T/output"
  run_case gate GH_OUT="false true"
  expect_rc "gate on a prerelease exits 1" 1
  expect_empty "gate on a prerelease lets nothing go" "$T/output"
}

gate_lets_a_final_release_through() {
  run_case gate GH_OUT="false false"
  expect_rc "gate on a final release exits 0" 0
  [ "$(cat "$T/output")" = "$(printf 'version=2.16.0\ngo=yes')" ] \
    && pass "gate writes version and go" || flunk "gate writes version and go" "$(cat "$T/output")"
  expect_in "gate asks for the tag release" "$T/gh.log" "repos/owner/repo/releases/tags/v2.16.0"
}

run_submit() {
  T=$(mktemp -d -p "$work")
  stub_tools
  mkdir -p "$T/tmp" "$T/versions"
  : > "$T/komac.log"
  three_manifests
  preview "$1" "$2"
  (
    export T PATH="$T/bin:$PATH" RUNNER_TEMP="$T/tmp" OUT="$T/out-dir" VERSION_DIR="$T/versions"
    bash "$root/scripts/winget.sh" submit
  ) > "$T/out" 2>&1
  rc=$?
}

submit_sends_a_complete_preview() {
  run_submit 3 tabear
  expect_rc "submit with a full preview exits 0" 0
  expect_in "submit syncs the fork" "$T/komac.log" "komac sync-fork"
  expect_in "submit sends with --yes" "$T/komac.log" "--yes"
  local synced sent
  synced=$(grep -n 'sync-fork' "$T/komac.log" | cut -d: -f1)
  sent=$(grep -n -- '--yes' "$T/komac.log" | cut -d: -f1)
  if [ -n "$synced" ] && [ -n "$sent" ] && [ "$synced" -lt "$sent" ]; then
    pass "submit syncs before it sends"
  else
    flunk "submit syncs before it sends" "sync-fork at '${synced}', --yes at '${sent}'"
  fi
  if grep -q $'\r' "$T/tmp/winget-preview.txt"; then
    flunk "submit saves the preview without CR" "CR found"
  else
    pass "submit saves the preview without CR"
  fi
}

submit_refuses_a_bad_preview() {
  run_submit 2 tabear
  expect_rc "submit with two of three manifests exits 1" 1
  expect_not_in "submit with two manifests never sends" "$T/komac.log" "--yes"
  expect_not_in "submit with two manifests never syncs" "$T/komac.log" "sync-fork"
  run_submit 3 LinkUnbound
  expect_rc "submit with the old name exits 1" 1
  expect_not_in "submit with the old name never sends" "$T/komac.log" "--yes"
}

manifests_without_an_installer_stops() {
  run_case manifests GH_OUT=""
  expect_rc "manifests with no asset exits 1" 1
  expect_in "manifests with no asset says so" "$T/out" "no asset of v2.16.0"
}

manifests_skips_a_version_already_published() {
  run_case manifests GH_OUT="https://example.com/tabear-installer-2.16.0-windows-x86_64.exe" KOMAC_JSON='["2.15.0","2.16.0"]'
  expect_rc "manifests for a published version exits 0" 0
  expect_in "manifests for a published version says send=no" "$T/output" "send=no"
  expect_not_in "manifests for a published version never updates" "$T/komac.log" "komac update"
}

retire_keeps_what_sorts_above_the_new_version_as_text() {
  run_case retire KOMAC_JSON='["2.8.0","2.9.0","2.10.0","2.11.0","2.12.0","2.13.0","2.14.0","2.16.0"]'
  expect_rc "retire exits 0" 0
  expect_in "retire removes the oldest version" "$T/komac.log" "komac remove rgdevment.LinkUnbound --version 2.8.0"
  expect_not_in "retire never removes one that sorts above as text" "$T/komac.log" "--version 2.9.0"
  expect_in "retire says why it kept it" "$T/out" "2.9.0 stays"
}

unknown_subcommand_is_usage() {
  run_case nonsense
  expect_rc "an unknown subcommand exits 2" 2
}

gate_without_a_token_stops
gate_refuses_what_is_not_a_final_tag
gate_refuses_a_release_it_cannot_use
gate_lets_a_final_release_through
submit_sends_a_complete_preview
submit_refuses_a_bad_preview
manifests_without_an_installer_stops
manifests_skips_a_version_already_published
retire_keeps_what_sorts_above_the_new_version_as_text
unknown_subcommand_is_usage

exit "$status"
