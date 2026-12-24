#!/usr/bin/env bash
# A package that leaves out a library installs, and then the app does not start: libxdo was missed that way once.
set -uo pipefail

if [ $# -lt 2 ] || [ $# -gt 3 ] || [ ! -f "$1" ] || [ ! -f "$2" ]; then
  echo "usage: check-linux-packages.sh <the .deb or .rpm> <the tauri.conf.json it was built from> [the semver it ships]" >&2
  exit 2
fi
package=$1
conf=$2
semver=${3:-}

status=0
amiss() {
  if [ -n "${GITHUB_ACTIONS:-}" ]; then
    printf '::error::%s\n' "$1"
  else
    printf 'x  %s\n' "$1"
  fi
  status=1
}
has() { grep -qxF -- "$1" <<< "$2"; }

unpacked=$(mktemp -d)
trap 'rm -rf "$unpacked"' EXIT

case "$package" in
  *.deb)
    format=deb
    needs=$(dpkg-deb --field "$package" Depends | tr ',' '\n' | sed 's/^ *//; s/ *$//')
    advises=$(dpkg-deb --field "$package" Recommends | tr ',' '\n' | sed 's/^ *//; s/ *$//')
    files=$(dpkg-deb --contents "$package" | awk '{print $NF}' | sed -E 's|^(\./)?|/|')
    dpkg-deb --extract "$package" "$unpacked" || amiss "the .deb could not be unpacked to read what its binaries link"
    ;;
  *.rpm)
    format=rpm
    needs=$(rpm -qp --requires "$package" 2> /dev/null | sed 's/ *$//')
    advises=$(rpm -qp --recommends "$package" 2> /dev/null | sed 's/ *$//')
    files=$(rpm -qp --list "$package" 2> /dev/null)
    # rpm 4.18 exits 1 after writing the whole payload when the package carries no LONGARCHIVESIZE, as the bundler's never does.
    { rpm2cpio "$package" 2> /dev/null || true; } | (cd "$unpacked" && cpio -idm --quiet) || amiss "the .rpm could not be unpacked to read what its binaries link"
    ;;
  *)
    echo "neither a .deb nor a .rpm: $package" >&2
    exit 2
    ;;
esac

while IFS= read -r one; do
  [ -n "$one" ] || continue
  has "$one" "$needs" || amiss "the .$format does not ask for «$one», which tauri.conf.json declares"
done < <(jq -r ".bundle.linux.$format.depends[]?" "$conf")

for bin in linkunbound-settings linkunbound-shell; do
  if ! has "/usr/bin/$bin" "$files" || [ ! -f "$unpacked/usr/bin/$bin" ]; then
    amiss "the .$format does not carry /usr/bin/$bin"
    continue
  fi
  if ! dynamic=$(objdump -p "$unpacked/usr/bin/$bin"); then
    amiss "objdump could not read what $bin links"
    continue
  fi
  for soname in $(awk '$1 == "NEEDED" && $2 ~ /^lib(xdo|webkit2gtk-4\.1|gtk-3)\.so\./ {print $2}' <<< "$dynamic"); do
    if [ "$format" = deb ]; then
      case "$soname" in
        libxdo.so.*) want="libxdo${soname#libxdo.so.}" ;;
        libwebkit2gtk-4.1.so.*) want="libwebkit2gtk-4.1-${soname#libwebkit2gtk-4.1.so.}" ;;
        libgtk-3.so.*) want="libgtk-3-${soname#libgtk-3.so.}" ;;
      esac
      grep -qE "^$(sed 's/[.]/\\./g' <<< "$want")( |$)" <<< "$needs" \
        || amiss "$bin links $soname, and the .deb does not depend on $want"
    else
      has "$soname()(64bit)" "$needs" || amiss "$bin links $soname, and the .rpm does not require it"
    fi
  done
  # Opened by name at start-up, so objdump never lists it, and neither GTK nor WebKitGTK brings it.
  if grep -aqF 'libxkbcommon-x11.so.0' "$unpacked/usr/bin/$bin"; then
    want=libxkbcommon-x11
    [ "$format" = rpm ] || want=libxkbcommon-x11-0
    has "$want" "$needs"$'\n'"$advises" || amiss "$bin opens libxkbcommon-x11.so.0, and the .$format neither requires nor recommends $want"
  fi
done

if [ "$format" = deb ]; then
  grep -qE '^libwebkit2gtk-4\.1-0 \(>= [0-9.]+\)$' <<< "$needs" \
    || amiss "the .deb does not hold WebKitGTK 4.1 to the version Ubuntu 24.04 brings"
fi
# The portals look the app up by its id, so no other name will do.
entry=/usr/share/applications/$(jq -r .identifier "$conf").desktop
if ! has "$entry" "$files" || [ ! -f "$unpacked$entry" ]; then
  amiss "the .$format does not carry $entry"
else
  grep -qxF 'Exec=linkunbound-shell %u' "$unpacked$entry" || amiss "$entry does not hand the link to the resident"
  for type in x-scheme-handler/http x-scheme-handler/https text/html application/xhtml+xml x-scheme-handler/tabear x-scheme-handler/linkunbound; do
    grep -qE "^MimeType=(.*;)?$(sed 's/[+]/[+]/g' <<< "$type");" "$unpacked$entry" || amiss "$entry does not declare $type"
  done
fi

# Without it, removing the package leaves the resident and the settings running.
if [ "$format" = deb ]; then
  removal=$(dpkg-deb --info "$package" prerm 2> /dev/null)
  dpkg-deb --ctrl-tarfile "$package" | tar -tvf - 2> /dev/null | grep -qE '^-..x.* (\./)?prerm$' \
    || amiss "the .deb's prerm is not executable, so dpkg would refuse to remove it"
else
  removal=$(rpm -qp --scripts "$package" 2> /dev/null | sed -n '/^preuninstall scriptlet/,/^[a-z]* *scriptlet/p')
fi
grep -qF '/usr/bin/linkunbound-shell' <<< "$removal" || amiss "the .$format does not stop tabear when it is removed"

# The updater reads this mark to pick the package it fetches.
if [ -f "$unpacked/usr/bin/linkunbound-settings" ]; then
  want_mark="__TAURI_BUNDLE_TYPE_VAR_$(tr '[:lower:]' '[:upper:]' <<< "$format")"
  marks=$(grep -aoE '__TAURI_BUNDLE_TYPE_VAR_[A-Z]{3}' "$unpacked/usr/bin/linkunbound-settings" | sort -u | paste -sd, -)
  [ "$marks" = "$want_mark" ] || amiss "linkunbound-settings is marked «${marks:-nothing}», not $want_mark, so the updater would not know it came in a .$format"
fi

# dpkg and rpm read 2.19.0-beta.1 as newer than 2.19.0, so a candidate ships as 2.19.0~beta.1 and 2.19.0-0.beta.1.
if [ -n "$semver" ]; then
  core=${semver%%-*}
  pre=""
  [ "$core" = "$semver" ] || pre=${semver#*-}
  if [ "$format" = deb ]; then
    want=$core
    [ -z "$pre" ] || want="$core~${pre//-/.}"
    got=$(dpkg-deb --field "$package" Version)
    stable=$core
    older() { dpkg --compare-versions "$1" lt "$2"; }
  else
    want=$core-1
    [ -z "$pre" ] || want="$core-0.${pre//-/.}"
    got=$(rpm -qp --queryformat '%{VERSION}-%{RELEASE}' "$package" 2> /dev/null)
    stable=$core-1
    older() { [ "$(rpm --eval "%{lua: print(rpm.vercmp('$1', '$2'))}")" = -1 ]; }
  fi
  [ "$got" = "$want" ] || amiss "the .$format says it is «$got», and $semver ships as $want"
  if [ -n "$pre" ] && ! older "$got" "$stable"; then
    amiss "the .$format's $got does not come before $stable, so the stable release would not replace it"
  fi
fi

[ "$status" -eq 0 ] && echo "$(basename "$package") asks for: $(paste -sd, <<< "$needs")"
exit $status
