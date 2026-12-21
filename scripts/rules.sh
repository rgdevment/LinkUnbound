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
  while IFS= read -r doc; do
    where+=("$doc")
  done < <(find locales \( -path 'locales/es/*' -o -path 'locales/es-*' \) -name '*.json' | sort)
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
  # blocks, a class of its own, the window behind a raw handle, the OS version and a default it keeps; its own audit test lists the
  # same files. platform/linux/webkit.rs sets WebKit's variables before any thread starts. The Linux
  # crate's image.rs only takes the address of the linker's __ehdr_start.
  local audited found
  audited="app/src-tauri/src/platform/linux/webkit.rs
app/src-tauri/src/platform/windows/shop.rs
crates/linkunbound-linux/src/image.rs
crates/linkunbound-mac/src/access.rs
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

# Code holds a system cfg only in a platform folder or a native crate's gate; a #[cfg(test)] covers only its braces.
system_cfg_stays_where_it_was_counted() {
  local measured verdict base ref kept=.github/system-cfg.txt
  if [ ! -f "$kept" ]; then
    amiss "$kept is not here, so the system cfg in tests were never counted"
    return
  fi
  measured=$(find crates app/src-tauri -name '*.rs' -not -path '*/target/*' -not -path '*/node_modules/*' -print0 \
    | sort -z | xargs -0 awk '
        FNR == 1 {
          fixed = FILENAME ~ /\/(tests|examples)\//
          gated = FILENAME == "crates/linkunbound-win/src/lib.rs" || FILENAME == "crates/linkunbound-mac/src/lib.rs" || FILENAME == "crates/linkunbound-linux/src/lib.rs"
          pending = 0; started = 0; depth = 0; carried = ""
          if (gated && /^#!\[cfg\(/) next
        }
        {
          line = $0
          gsub(/"([^"\\]|\\.)*"/, "\"\"", line)
          gsub(/\047([^\047\\]|\\.)\047/, "\047 \047", line)
          sub(/\/\/.*/, "", line)
          rest = line
          # An attribute cannot sit inside another, so a new one, or a long run, drops a cfg that never closed.
          if (carried != "" && (line ~ /^[[:space:]]*#!?\[/ || ++carried_for > 20)) carried = ""
          continued = carried != ""
          if (!continued && !pending && !depth && sub(/^[[:space:]]*#\[cfg\(test\)\]/, "", rest)) pending = 1
          if (!continued && pending && !started && rest !~ /^[[:space:]]*(#\[.*)?$/) {
            if (rest ~ /^[[:space:]]*(pub[^[:space:]]*[[:space:]]+)?((unsafe|async|const|default|extern([[:space:]]+"")?)[[:space:]]+)*(mod|fn|impl|use|const|static|struct|enum|type|trait|union|macro_rules!)([[:space:]<({!]|$)/) started = 1
            else pending = 0
          }
          # A cfg whose parentheses close on a later line is read whole, once, as of the line it opened on.
          if (continued) carried = carried " " line
          else if (match(line, /cfg(_attr)?!?\(/)) { carried = substr(line, RSTART); carried_for = 0; in_tests = fixed || pending || depth }
          if (carried != "") {
            left = gsub(/\(/, "(", carried); right = gsub(/\)/, ")", carried)
            if (left <= right) {
              if (carried ~ /^cfg(_attr)?!?\(.*(windows|macos|unix|target_os|target_family|linux)/) {
                if (in_tests) tests[FILENAME]++; else code[FILENAME]++
                seen[FILENAME] = 1
              }
              carried = ""
            }
          }
          if (pending || depth) {
            opened = gsub(/\{/, "{", line); closed = gsub(/\}/, "}", line)
            depth += opened - closed
            if (opened || closed || line ~ /;/) pending = started = 0
            if (depth < 0) depth = 0
          }
        }
        END { for (at in seen) print code[at] + 0, tests[at] + 0, at }')
  if [ -z "$measured" ]; then
    amiss "no system cfg was found to count, so the ledger was never looked at"
    return
  fi
  base=
  for ref in "${GITHUB_BASE_REF:-}" "origin/${GITHUB_BASE_REF:-}" origin/main main; do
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
      FILENAME == ARGV[1] {
        sub(/\r$/, "")
        if (NF == 0 || $1 ~ /^#/) next
        if (NF != 2 || $1 !~ /^[0-9]+$/) printf "line %d of .github/system-cfg.txt is not `<tests> <file>`; it counts tests only\n", FNR
        else kept[$2] = $1
        next
      }
      FILENAME == ARGV[2] {
        sub(/\r$/, "")
        if ($1 ~ /^#/) next
        if (NF == 3) base[$3] = $2
        else if (NF == 2) base[$2] = $1
        next
      }
      {
        if (allowed($3)) next
        if ($1 > 0) printf "%s has %d system cfg in its code. Code asks a platform folder through its contract; no line in .github/system-cfg.txt makes room for it\n", $3, $1
        if ($2 == 0) next
        seen[$3] = 1
        if (!($3 in kept)) printf "%s has %d system cfg in its tests and was never counted. A new one belongs in a platform folder; it does not go into .github/system-cfg.txt\n", $3, $2
        else if (kept[$3] > $2) printf "%s is down to %d system cfg in its tests from %d. Write `%d %s` into .github/system-cfg.txt so it cannot grow back\n", $3, $2, kept[$3], $2, $3
        else if (kept[$3] < $2) printf "%s has %d system cfg in its tests and %d is the ceiling. Put the knowledge in a platform folder; the ceiling only goes down\n", $3, $2, kept[$3]
      }
      END {
        for (at in kept) {
          if (!(at in seen)) printf "%s is in .github/system-cfg.txt and has no system cfg left in its tests; take the line out\n", at
          if (has_base == 1 && kept[at] > base[at] + 0) printf "%s: the tests ceiling went up from %d to %d. It only goes down\n", at, base[at] + 0, kept[at]
        }
      }
    ' "$kept" <(printf '%s\n' "$base") <(printf '%s\n' "$measured") | sort)
  if [ -n "$verdict" ]; then
    while IFS= read -r said; do amiss "$said"; done <<< "$verdict"
  else
    went_well "no system cfg in code outside the platform folders, and none in tests beyond what was counted"
  fi
}

checks=(no_prose_blocks nothing_past_what_a_person_holds read_by_a_person written_in_english nothing_the_core_prints
  nothing_the_core_knows_of_a_platform nothing_that_takes_the_picker_down unsafe_stays_where_it_was_audited
  workflows_github_will_load system_cfg_stays_where_it_was_counted)

cd "$(dirname "$0")/.." || exit 2
# A check named alone runs alone, so a test can judge one rule against a tree it made up.
[ $# -gt 0 ] || set -- "${checks[@]}"
for check; do
  case " ${checks[*]} " in
    *" $check "*) "$check" ;;
    *) amiss "there is no check named $check" ;;
  esac
done
exit $status
