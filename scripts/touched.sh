#!/usr/bin/env bash
set -euo pipefail

base=${1:-}
flags=(rust picker deps packaging notices crates mac settings window stryker)

everything() {
  printf '%s=true\n' "${flags[@]}"
  exit 0
}

[ -n "$base" ] || everything

# A base this checkout cannot reach says nothing about the branch, so it runs the whole suite.
from=$(git merge-base "$base" HEAD 2> /dev/null) || everything
# A rename is the old path gone and the new one added; read as one, the old path would go unseen.
changed=$(git diff --no-renames --name-only "$from" HEAD)
present=$(git diff --no-renames --name-only --diff-filter=d "$from" HEAD)

grep -qx 'scripts/touched\.sh' <<< "$changed" && everything

either() { grep -qE "$1" <<< "$2" && echo true || echo false; }

# A path not known to stay out of Rust's way counts as Rust, so a new one runs the whole suite.
outside_rust='^(app/src/|app/(\.gitignore|biome\.json|index\.html|package(-lock)?\.json|stryker\.config\.json|tsconfig(\.node)?\.json|vite\.config\.ts)$|hooks/|packaging/|resources/|(CLA|CODE_OF_CONDUCT|COMMERCIAL|CONTRIBUTING|PRIVACY|README|SECURITY|TRANSLATING)\.md$|package(-lock)?\.json$|\.markdownlint-cli2\.jsonc$|\.editorconfig$|\.github/(FUNDING|dependabot|labeler)\.yml$|\.github/pull_request_template\.md$|\.github/ISSUE_TEMPLATE/|\.github/(not-this-spanish|oversized)\.txt$|\.github/workflows/(bundle|caches|cla|cla-recheck|commits|contributors|feed|mutants|mutants-sweep|outside-ci|release|rules|update-badge)\.yml$)'
news_the_resident_embeds='app/src/news\.json'
first=$( { grep -x "$news_the_resident_embeds" <<< "$changed"; grep -vE "$outside_rust" <<< "$changed"; } \
  | grep -v '^$' | head -1 || true)
echo "the first path Rust has to answer for: ${first:-none}" >&2

# Every flag below names the paths it knows; a path none of them knows runs everything, not only Rust.
known="$outside_rust|^(crates|app/src-tauri|vendor|locales|scripts|\.cargo|\.github)/|^(Cargo\.(toml|lock)|rust-toolchain\.toml|rustfmt\.toml|deny\.toml|\.gitattributes|\.gitignore|LICENSE|THIRD-PARTY-(BUNDLED|LICENSES)\.md)$"
stranger=$(grep -vE "$known" <<< "$changed" | grep -v '^$' | head -1 || true)
if [ -n "$stranger" ]; then
  echo "a path no flag knows: $stranger" >&2
  everything
fi

ci='^\.github/workflows/ci\.yml$'
mutants='^(\.github/workflows/mutants\.yml|\.cargo/mutants\.toml)$'
stryker='^(\.github/workflows/mutants\.yml|app/stryker\.config\.json)$'

rust=$([ -n "$first" ] && echo true || echo false)
# markdown.test.ts reads the notices the release ships, so they are the picker's to answer for too.
picker=$(either "^app/([^/]+|src/.*)$|^THIRD-PARTY-(BUNDLED|LICENSES)\.md$|$ci" "$changed")
echo "rust=$rust"
echo "picker=$picker"
echo "deps=$(either "(^|/)(Cargo\.(toml|lock)|package(-lock)?\.json)$|^deny\.toml$|$ci" "$changed")"
packaging=$(either '^(app/src-tauri/(nsis/|installer\.nsi$|Info\.plist|tauri\.conf\.json|Cargo\.toml|build\.rs)|app/package-lock\.json$|locales/|scripts/((sidecar|digest|check-installer|check-linux-packages)\.sh|bundle-texts\.mjs)|Cargo\.toml$|\.github/workflows/(bundle|release)\.yml$|\.github/actions/bundler/)' "$present")
# What the code says is what the installer and the bundle carry, so a branch that moves either builds them.
if [ "$rust" = true ] || [ "$picker" = true ]; then packaging=true; fi
echo "packaging=$packaging"
echo "notices=$(either '^(scripts/third-party\.mjs|THIRD-PARTY-(BUNDLED|LICENSES)\.md|scripts/licences/.*|Cargo\.(lock|toml)|.*/Cargo\.toml|app/package(-lock)?\.json|app/src/.*|app/index\.html|app/vite\.config\.ts|\.github/workflows/rules\.yml)$' "$present")"
echo "crates=$(either "^crates/linkunbound-(linux|platform|core|shell)/|$mutants" "$changed")"
echo "mac=$(either "^crates/linkunbound-(mac|platform|core|shell)/|$mutants" "$changed")"
echo "settings=$(either "^app/src-tauri/src/|$mutants" "$changed")"
echo "window=$(either "^app/src/|$stryker" "$changed")"
echo "stryker=$(either "$stryker" "$changed")"
