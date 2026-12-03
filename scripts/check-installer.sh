#!/usr/bin/env bash
# If the folder, the uninstall key or the startup value change, an update no longer finds the install it replaces.
set -uo pipefail

if [ $# -ne 2 ] || [ ! -f "$1" ] || [ ! -f "$2" ]; then
  echo "usage: check-installer.sh <the installer.nsi the bundler generated> <the hooks it includes>" >&2
  exit 2
fi

flat=$(mktemp)
trap 'rm -f "$flat"' EXIT
cat "$1" "$2" | tr -d '\r' > "$flat"

status=0
amiss() {
  if [ -n "${GITHUB_ACTIONS:-}" ]; then
    printf '::error::%s\n' "$1"
  else
    printf 'x  %s\n' "$1"
  fi
  status=1
}

want() {
  grep -qF -- "$1" "$flat" || amiss "the generated installer does not $2"
}

never() {
  local found
  found=$(grep -nE -- "$1" "$flat" || true)
  [ -z "$found" ] || amiss "the generated installer builds $2 from PRODUCTNAME: $found"
}

want '!define HOMENAME "LinkUnbound"' \
  "name the home of every install LinkUnbound"
want '!define PRODUCTNAME "tabear"' \
  "call the program tabear on screen"
want '!define MANUFACTURER "rgdevment"' \
  "keep rgdevment as the publisher the key is filed under"
want '!define UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${HOMENAME}"' \
  "keep the uninstall key an update replaces, so Installed apps shows one entry"
want '!define MANUPRODUCTKEY "${MANUKEY}\${HOMENAME}"' \
  "keep HKCU\Software\rgdevment\LinkUnbound, where it finds the install it is replacing"
want '!define MULTIUSER_INSTALLMODE_INSTDIR "${HOMENAME}"' \
  "name the install folder LinkUnbound"
want 'StrCpy $INSTDIR "$LOCALAPPDATA\Programs\${HOMENAME}"' \
  "install into %LOCALAPPDATA%\Programs\LinkUnbound, the folder 2.x lives in"
want 'DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${HOMENAME}"' \
  "take away the Run\LinkUnbound value when it uninstalls"
want 'DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "LinkUnbound"' \
  "take away Run\LinkUnbound in its uninstall hook"
want 'DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "LinkUnbound"' \
  "take away StartupApproved\Run\LinkUnbound in its uninstall hook"
want '${OrIf} $R0 <> 0' \
  "tell the old uninstaller it is an update when run by hand, so it keeps the default browser and Run\LinkUnbound"
want 'Rename "$SMPROGRAMS\${HOMENAME}.lnk" "$SMPROGRAMS\${PRODUCTNAME}.lnk"' \
  "turn the LinkUnbound.lnk of 2.x into the one it names"
want 'Delete "$SMPROGRAMS\${HOMENAME}.lnk"' \
  "drop LinkUnbound.lnk when it is the one left over"

cli=$(node -p 'require("./app/package-lock.json").packages["node_modules/@tauri-apps/cli"]?.version ?? ""' 2>/dev/null || true)
want "; From the installer.nsi of @tauri-apps/cli ${cli:-?}" \
  "come from the installer.nsi of the CLI the lockfile names; bring the template up to that version"

never 'Uninstall\\\$\{PRODUCTNAME\}' "the uninstall key"
never 'MANUKEY\}\\\$\{PRODUCTNAME\}' "the key under the publisher"
never 'Programs\\\$\{PRODUCTNAME\}' "the install folder"
never 'LOCALAPPDATA\\\$\{PRODUCTNAME\}' "a folder in the data or the install"
never 'PROGRAMFILES(64)?\\\$\{PRODUCTNAME\}' "an all-users install folder"
never 'CurrentVersion\\Run" "\$\{PRODUCTNAME\}"' "the startup value"

exit $status
