#!/usr/bin/env bash
set -uo pipefail

status=0

amiss() {
  if [ -n "${GITHUB_ACTIONS:-}" ]; then
    printf '::error::%s\n' "$1"
  else
    printf 'x  %s\n' "$1"
  fi
  status=1
}

went_well() {
  [ -n "${GITHUB_ACTIONS:-}" ] || printf 'ok %s\n' "$1"
}

# grep answers 1 when it finds nothing and 2 when it could not look; only 1 is a pass.
looked_through() {
  case $2 in
    0) amiss "$1"; return 1 ;;
    1) return 0 ;;
    *) amiss "$3"; return 1 ;;
  esac
}

no_prose_blocks() {
  local found
  found=$(find crates/*/src app/src-tauri/src -name '*.rs' -print0 \
    | xargs -0 awk '
        FNR == 1 { run = 0 }
        /^[[:space:]]*\/\/\// { run = 0; next }
        /^[[:space:]]*\/\// && !/\/\/!|TODO|FIXME|SAFETY|noqa|https?:\/\// { run++; if (run == 4) print FILENAME ":" FNR; next }
        { run = 0 }')
  if [ -n "$found" ]; then
    printf '%s\n' "$found"
    amiss "four lines of comment is prose; that belongs in the planning notes"
  else
    went_well "no prose blocks in the code"
  fi
}

nothing_past_what_a_person_holds() {
  local measured verdict
  measured=$(find crates/*/src app/src app/src-tauri/src \( -name '*.rs' -o -name '*.ts' -o -name '*.tsx' \) \
    | grep -vE 'node_modules|/tests/|\.test\.|i18n\.ts' \
    | sort | tr '\n' '\0' | xargs -0 wc -l | awk '$2 != "total" { print $1, $2 }')
  if [ -z "$measured" ]; then
    amiss "no source file was found to measure, so the ceiling was never looked at"
    return
  fi
  verdict=$(awk -v ceiling=1500 '
      FILENAME == ARGV[1] { sub(/\r$/, ""); if ($2 != "") kept[$2] = $1; next }
      {
        seen[$2] = 1
        if (!($2 in kept)) {
          if ($1 > ceiling) printf "%s is %d lines of code; %d is the ceiling. Split it along a seam, or say why it belongs in .github/oversized.txt\n", $2, $1, ceiling
        } else if ($1 > kept[$2]) {
          printf "%s was already over the ceiling at %d lines and grew to %d. What is above it only shrinks\n", $2, kept[$2], $1
        } else if ($1 < kept[$2]) {
          printf "%s is down to %d lines from %d. Write that into .github/oversized.txt so it cannot grow back\n", $2, $1, kept[$2]
        }
      }
      END { for (at in kept) if (!(at in seen)) printf "%s is in .github/oversized.txt and no longer exists; take the line out\n", at }
    ' .github/oversized.txt <(printf '%s\n' "$measured"))
  if [ -n "$verdict" ]; then
    while IFS= read -r said; do amiss "$said"; done <<< "$verdict"
  else
    went_well "no file grows past what a person can hold"
  fi
}

read_by_a_person() {
  local where=(app/src/i18n.ts crates/linkunbound-core/src/i18n.rs) doc
  if [ ! -f .github/not-this-spanish.txt ]; then
    amiss "the words the Spanish may not use are not here, so nobody looked for them"
    return
  fi
  while IFS= read -r doc; do
    where+=("$doc")
  # Not the worktrees and vendored crates a checkout may hold beside what it tracks.
  done < <(find . \( \( -path './.*' ! -path ./.github ! -path './.github/*' \) -o -path ./vendor -o -path ./target -o -name node_modules \) -prune \
    -o -name '*.md' -print | sort)
  grep -niEf .github/not-this-spanish.txt "${where[@]}"
  looked_through \
    "the Spanish a person reads is neutral, with no voseo and nothing peninsular" $? \
    "the Spanish a person reads could not be looked through where it is written" \
    && went_well "the Spanish a person reads"
}

written_in_english() {
  local found named
  found=$(grep -rnE '\b(regla|reglas|navegador|perfil|dominio|origen|ventana) *:' \
    crates/*/src app/src-tauri/src --include='*.rs')
  if [ $? -gt 1 ]; then
    amiss "the source could not be looked through for Spanish identifiers"
    return
  fi
  named=$(printf '%s\n' "$found" | grep -v '"' | grep -v '^$')
  if [ -n "$named" ]; then
    printf '%s\n' "$named"
    amiss "identifiers are English; what a person reads lives in the locales"
  else
    went_well "identifiers in English"
  fi
}

nothing_the_core_prints() {
  grep -rn 'println!\|eprintln!\|print!\|dbg!' crates/linkunbound-core/src crates/linkunbound-platform/src --include='*.rs'
  looked_through \
    "linkunbound-core and linkunbound-platform must not print: the picker inherits it as garbage" $? \
    "linkunbound-core and linkunbound-platform could not be looked through for what they print" \
    && went_well "the core and the platform crate produce no terminal output"
}

nothing_the_core_knows_of_a_platform() {
  grep -rn 'use tauri\|use windows\|use winreg\|use objc2' crates/linkunbound-core/src --include='*.rs'
  looked_through \
    "the core is pure logic; platform code belongs in its own crate" $? \
    "linkunbound-core could not be looked through for platform dependencies" \
    && went_well "the core stays free of platform and UI dependencies"
}

# Tests live inline, below `#[cfg(test)]`; only what is above it ships.
nothing_that_takes_the_picker_down() {
  local found
  found=$(find crates/linkunbound-core/src crates/linkunbound-platform/src -name '*.rs' -print0 \
    | xargs -0 awk '
        FNR == 1 { testing = 0 }
        /^#\[cfg\(test\)\]/ { testing = 1 }
        !testing && /\.unwrap\(\)|\.expect\(|panic!\(|unreachable!\(|todo!\(/ { print FILENAME ":" FNR ": " $0 }')
  if [ -n "$found" ]; then
    printf '%s\n' "$found"
    amiss "the core answers, it never stops: a panic reaches the person as a picker that never came"
  else
    went_well "nothing in the core or the platform crate panics"
  fi
}

unsafe_stays_where_it_was_audited() {
  # native.rs is the Win32 surface the picker needs; fonts.rs asks DirectWrite and CoreText for
  # the installed families; platform/windows/shop.rs talks to the Store and reaches unsafe only to hand it a window
  # handle and to join the process apartment. The Mac crate reaches it for framework statics,
  # blocks, a class of its own and the window behind a raw handle; its own audit test lists the
  # same files.
  local audited found
  audited="app/src-tauri/src/platform/windows/shop.rs
crates/linkunbound-mac/src/events.rs
crates/linkunbound-mac/src/fonts.rs
crates/linkunbound-mac/src/glass.rs
crates/linkunbound-mac/src/icons.rs
crates/linkunbound-mac/src/native.rs
crates/linkunbound-mac/src/registration.rs
crates/linkunbound-mac/src/startup.rs
crates/linkunbound-mac/tests/main_thread.rs
crates/linkunbound-win/src/fonts.rs
crates/linkunbound-win/src/native.rs"
  found=$(grep -rln 'allow(unsafe_code)' crates app/src-tauri/src --include='*.rs' | sort)
  if [ "$found" != "$(printf '%s\n' "$audited" | sort)" ]; then
    printf '%s\n' "$found"
    amiss "unsafe is allowed somewhere new; audit it and update this list"
  else
    went_well "unsafe stays where it was audited"
  fi
}

# Valid YAML GitHub will not load: a column-zero line, left when an edit drops a continuation backslash.
workflows_github_will_load() {
  local lines found
  lines=$(grep -nE '^[^[:space:]#]' .github/workflows/*.yml .github/actions/*/action.yml)
  if [ $? -gt 1 ]; then
    amiss "the workflows could not be looked through for lines in column zero"
    return
  fi
  found=$(printf '%s\n' "$lines" \
    | grep -vE ':[0-9]+:(name|on|permissions|jobs|env|concurrency|defaults|run-name|description|inputs|outputs|runs):')
  if [ -n "$found" ]; then
    printf '%s\n' "$found"
    amiss "a line starts in column zero that is not a top-level key, and GitHub will not load that workflow"
  else
    went_well "every workflow keeps its lines inside their keys"
  fi
}

# The ledger is per file, code and tests apart, and only goes down; platform folders are where a new cfg belongs.
system_cfg_stays_where_it_was_counted() {
  local measured verdict base ref kept=.github/system-cfg.txt
  if [ ! -f "$kept" ]; then
    amiss "$kept is not here, so the system cfg were never counted"
    return
  fi
  measured=$(find crates app/src-tauri -name '*.rs' -not -path '*/target/*' -not -path '*/node_modules/*' -print0 \
    | sort -z | xargs -0 awk '
        FNR == 1 { testing = FILENAME ~ /\/(tests|examples)\// }
        /^[[:space:]]*#\[cfg\(test\)\]/ { testing = 1 }
        /cfg(_attr)?!?\(.*(windows|macos|unix|target_os|target_family|linux)/ {
          if (testing) tests[FILENAME]++; else code[FILENAME]++
          seen[FILENAME] = 1
        }
        END { for (at in seen) print code[at] + 0, tests[at] + 0, at }')
  if [ -z "$measured" ]; then
    amiss "no system cfg was found to count, so the ledger was never looked at"
    return
  fi
  base=
  for ref in "${GITHUB_BASE_REF:-}" "origin/${GITHUB_BASE_REF:-}" origin/refactor/platform-contracts \
    refactor/platform-contracts origin/main main; do
    case $ref in '' | origin/) continue ;; esac
    if ref=$(git merge-base HEAD "$ref" 2> /dev/null); then
      base=$(git show "$ref:$kept" 2> /dev/null)
      break
    fi
  done
  verdict=$(awk -v has_base="$([ -n "$base" ] && echo 1 || echo 0)" '
      function allowed(at) {
        return at ~ /^crates\/linkunbound-platform\// || at ~ /^crates\/linkunbound-shell\/src\/platform\// \
          || at ~ /^app\/src-tauri\/src\/platform\// || at == "crates/linkunbound-shell/build.rs"
      }
      function ceiling(kind, at, was, now,   line) {
        line = (kind == "code" ? now " " kept_t[at] : kept_c[at] " " now) " " at
        if (was > now) printf "%s is down to %d %s cfg from %d. Write `%s` into .github/system-cfg.txt so it cannot grow back\n", at, now, kind, was, line
        else if (was < now) printf "%s has %d system cfg in its %s and %d is the ceiling. Put the knowledge in a platform folder; the ceiling only goes down\n", at, now, kind, was
      }
      FILENAME == ARGV[1] { sub(/\r$/, ""); if ($3 != "" && $1 !~ /^#/) { kept_c[$3] = $1; kept_t[$3] = $2 } next }
      FILENAME == ARGV[2] { sub(/\r$/, ""); if ($3 != "" && $1 !~ /^#/) { base_c[$3] = $1; base_t[$3] = $2 } next }
      {
        if (allowed($3)) next
        seen[$3] = 1
        if (!($3 in kept_c)) {
          printf "%s has %d system cfg and was never counted. A new one belongs in a platform folder; it does not go into .github/system-cfg.txt\n", $3, $1 + $2
        } else {
          ceiling("code", $3, kept_c[$3], $1)
          ceiling("tests", $3, kept_t[$3], $2)
        }
      }
      END {
        for (at in kept_c) {
          if (!(at in seen)) printf "%s is in .github/system-cfg.txt and has no system cfg left; take the line out\n", at
          if (has_base == 1) {
            if (kept_c[at] > base_c[at] + 0) printf "%s: the code ceiling went up from %d to %d. It only goes down\n", at, base_c[at] + 0, kept_c[at]
            if (kept_t[at] > base_t[at] + 0) printf "%s: the tests ceiling went up from %d to %d. It only goes down\n", at, base_t[at] + 0, kept_t[at]
          }
        }
      }
    ' "$kept" <(printf '%s\n' "$base") <(printf '%s\n' "$measured") | sort)
  if [ -n "$verdict" ]; then
    while IFS= read -r said; do amiss "$said"; done <<< "$verdict"
  else
    went_well "no system cfg beyond what was counted"
  fi
}

cd "$(dirname "$0")/.." || exit 2
no_prose_blocks
nothing_past_what_a_person_holds
read_by_a_person
written_in_english
nothing_the_core_prints
nothing_the_core_knows_of_a_platform
nothing_that_takes_the_picker_down
unsafe_stays_where_it_was_audited
workflows_github_will_load
system_cfg_stays_where_it_was_counted
exit $status
