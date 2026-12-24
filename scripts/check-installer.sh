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

gone() {
  ! grep -qE -- "$1" "$flat" || amiss "the generated installer $2"
}

never() {
  local found
  found=$(grep -nE -- "$1" "$flat" || true)
  [ -z "$found" ] || amiss "the generated installer builds $2 from PRODUCTNAME: $found"
}

want '!define HOMENAME "LinkUnbound"' \
  "name the home of every install LinkUnbound"
want '!define PRODUCTNAME "TaBear"' \
  "call the program TaBear on screen"
want 'Rename "$SMPROGRAMS\${FORMERCASE}.lnk" "$SMPROGRAMS\${PRODUCTNAME}.lnk"' \
  "give the shortcut of an earlier install the name as it is written now"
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
want '${OrIf} $VersionCompareResult <> 0' \
  "tell the old uninstaller it is an update when run by hand, so it keeps the default browser and Run\LinkUnbound"
want 'Rename "$SMPROGRAMS\${HOMENAME}.lnk" "$SMPROGRAMS\${PRODUCTNAME}.lnk"' \
  "turn the LinkUnbound.lnk of 2.x into the one it names"
want 'Delete "$SMPROGRAMS\${HOMENAME}.lnk"' \
  "drop LinkUnbound.lnk when it is the one left over"
want 'ReadRegStr $FormerUninstall SHCTX "${UNINSTKEY}" "UninstallString"' \
  "read the uninstall string of the install it replaces, to tell an update from a first install"
want 'StrCpy $FormerUninstall ""' \
  "clear FormerUninstall when the old install is not ours to replace"
want '${OrIf} $FormerUninstall == ""' \
  "write Run\LinkUnbound on a first install too, not only when an update finds ours"
want 'WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "LinkUnbound" '\''"$INSTDIR\linkunbound-shell.exe" --hushed'\''' \
  "start the resident from the install folder, hushed, with Windows"
want '!insertmacro CloseOwnIfRunning "$INSTDIR\linkunbound-shell.exe"' \
  "close the shell under the install folder only, so the Store build keeps running"
gone '^[[:space:]]*!insertmacro CheckIfAppIsRunning' \
  "still inserts CheckIfAppIsRunning, which closes the Store build's window too"

want 'FindFirst $R5 $R6 "$LOCALAPPDATA\Packages\rgdevment.LinkUnbound-BrowserPicker_*"' \
  "look for a Store copy before touching the data it shares"
want '${If} $R6 == ""' \
  "touch the shared data only when no Store copy is installed"
want '!insertmacro ForgetSettingsIn "$PROFILE\.tabear"' \
  "take its own files from the shared folder when asked to delete the data"
want '!insertmacro ForgetSettingsIn "$LOCALAPPDATA\${HOMENAME}"' \
  "take its own files from the folder 2.x kept them in when asked to delete the data"
for one in rules.json preferences.json browsers.json shortcut theme locale edge_warning_dismissed \
  global_hotkey picked apps-seen.json shortcut-state shortcut-asked errors.log tabear.log tabear.log.1 runs.json \
  rules.1x.json browsers.1x.json preferences.unread.json \
  rules.lock preferences.lock browsers.lock update.json updating.json feed.json .sources.json .sources.lock \
  .tucked lives-in.txt MOVED.txt '*.tmp'; do
  want "Delete \"\${DIR}\\$one\"" "take $one by name when asked to delete the data"
done
want 'RMDir /r "$LOCALAPPDATA\${BUNDLEID}"' "sweep the webview's cache when it uninstalls"
want 'RMDir "${DIR}"' "leave each data folder standing unless it is already empty"
stray=$(grep -oiE 'RmDir( /[A-Za-z]+)* /r "[^"]*"' "$flat" \
  | grep -iE '(\.tabear|\$\{HOMENAME\}|\$\{DIR\})"$' || true)
[ -z "$stray" ] || amiss "the generated installer deletes a whole data folder at once: $stray"

cli=$(node .github/actions/bundler/locked.mjs app/pnpm-lock.yaml 2>/dev/null || true)
want "; From the installer.nsi of @tauri-apps/cli ${cli:-?}" \
  "come from the installer.nsi of the CLI the lockfile names; bring the template up to that version"

never 'Uninstall\\\$\{PRODUCTNAME\}' "the uninstall key"
never 'WINDOWSUNINSTKEY\}\\\$\{PRODUCTNAME\}' "the uninstall key"
never 'MANUKEY\}\\\$\{PRODUCTNAME\}' "the key under the publisher"
never 'Programs\\\$\{PRODUCTNAME\}' "the install folder"
never 'LOCALAPPDATA\\\$\{PRODUCTNAME\}' "a folder in the data or the install"
never 'PROGRAMFILES(32|64)?\\\$\{PRODUCTNAME\}' "an all-users install folder"
never 'CurrentVersion\\Run" "\$\{PRODUCTNAME\}"' "the startup value"

exit $status
