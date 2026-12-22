; One pass over the processes the Restart Manager listed: counts ($R7) or ends ours, never another.
!macro CloseOwnEach executablePath ending
  StrCpy $8 0
  ${DoWhile} $8 < $7
    IntOp $R4 $8 * 668
    IntOp $R4 $9 + $R4
    System::Call '*$R4(i .R4)'
    System::Call 'kernel32::OpenProcess(i 0x1000, i 0, i R4) p .R5'
    ${If} $R5 <> 0
      System::Call 'kernel32::QueryFullProcessImageNameW(p R5, i 0, w .R6, *i ${NSIS_MAX_STRLEN}) i .r0'
      System::Call 'kernel32::CloseHandle(p R5)'
      ${If} $0 <> 0
      ${AndIf} $R6 == "${executablePath}"
        !if ${ending} == 1
          System::Call 'kernel32::OpenProcess(i 0x00100001, i 0, i R4) p .R5'
          ${If} $R5 <> 0
            System::Call 'kernel32::TerminateProcess(p R5, i 1)'
            System::Call 'kernel32::WaitForSingleObject(p R5, i 5000) i .r0'
            System::Call 'kernel32::CloseHandle(p R5)'
            ${IfThen} $0 <> 0 ${|} StrCpy $R0 2 ${|}
          ${Else}
            StrCpy $R0 2
          ${EndIf}
        !else
          IntOp $R7 $R7 + 1
        !endif
      ${EndIf}
    ${EndIf}
    IntOp $8 $8 + 1
  ${Loop}
!macroend

; By the file under $INSTDIR, never by name: the Store build runs a linkunbound-shell.exe of its own.
!macro CloseOwnIfRunning executablePath productName
  !define CloseOwnID ${__LINE__}
  Push $4
  Push $5
  Push $6
  Push $7
  Push $8
  Push $9
  Push $R4
  Push $R5
  Push $R6
  Push $R7
  nsis_tauri_utils::StrReplace "$(appRunning)" "{{product_name}}" "${productName}"
  Pop $R1
  nsis_tauri_utils::StrReplace "$(appRunningOkKill)" "{{product_name}}" "${productName}"
  Pop $R2
  nsis_tauri_utils::StrReplace "$(failedToKillApp)" "{{product_name}}" "${productName}"
  Pop $R3
  StrCpy $R0 0
  StrCpy $R7 0
  System::Call 'RSTRTMGR::RmStartSession(*i .r4, i 0, w .r5) i .r0'
  ${If} $0 = 0
    System::Call '*(&w${NSIS_MAX_STRLEN} "${executablePath}") p .r5'
    System::Call '*(p r5) p .r6'
    System::Call 'RSTRTMGR::RmRegisterResources(i r4, i 1, p r6, i 0, p 0, i 0, p 0) i .r0'
    ${If} $0 = 0
      System::Call 'RSTRTMGR::RmGetList(i r4, *i .r7, *i 0, p 0, *i .r8) i .r0'
      ${If} $0 = 234
        IntOp $8 $7 * 668
        System::Alloc $8
        Pop $9
        System::Call 'RSTRTMGR::RmGetList(i r4, *i .r8, *i r7 r7, p r9, *i .r8) i .r0'
        ${If} $0 = 0
          !insertmacro CloseOwnEach "${executablePath}" 0
          ${If} $R7 > 0
            IfSilent close_${CloseOwnID} 0
            ${IfThen} $PassiveMode != 1 ${|} MessageBox MB_OKCANCEL $R2 IDOK close_${CloseOwnID} IDCANCEL cancel_${CloseOwnID} ${|}
            close_${CloseOwnID}:
              !insertmacro CloseOwnEach "${executablePath}" 1
              Goto closed_${CloseOwnID}
            cancel_${CloseOwnID}:
              StrCpy $R0 1
            closed_${CloseOwnID}:
          ${EndIf}
        ${Else}
          DetailPrint "RmGetList: $0"
        ${EndIf}
        System::Free $9
      ${ElseIf} $0 <> 0
        DetailPrint "RmGetList: $0"
      ${EndIf}
    ${Else}
      DetailPrint "RmRegisterResources: $0"
    ${EndIf}
    System::Free $6
    System::Free $5
    System::Call 'RSTRTMGR::RmEndSession(i r4)'
  ${Else}
    DetailPrint "RmStartSession: $0"
  ${EndIf}
  Pop $R7
  Pop $R6
  Pop $R5
  Pop $R4
  Pop $9
  Pop $8
  Pop $7
  Pop $6
  Pop $5
  Pop $4
  ${If} $R0 = 1
    Abort $R1
  ${ElseIf} $R0 = 2
    Abort $R3
  ${EndIf}
  !undef CloseOwnID
!macroend

; Inno wrote the key under the plain app id, with no braces: `AppId={{APP_ID}}` in that template
; is a placeholder the packaging tool filled, not Inno's own `{{` escape. An earlier 1.x spelled
; it differently again, so the name is something to look for rather than to guess.
Function FindLegacyUninstaller
  Push $1
  Push $2
  Push $3
  Push $4
  StrCpy $4 ""
  StrCpy $1 0
  lu_next_key:
    EnumRegKey $2 HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall" $1
    ${If} $2 == ""
      Goto lu_no_more
    ${EndIf}
    IntOp $1 $1 + 1
    ; The app id 1.x was built with, however its installer decided to write it down.
    StrCpy $3 $2 8
    ${If} $3 != "7B2F4A1E"
      Goto lu_next_key
    ${EndIf}
    ReadRegStr $4 HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\$2" "UninstallString"
    ${If} $4 != ""
      Goto lu_no_more
    ${EndIf}
    Goto lu_next_key
  lu_no_more:
  StrCpy $0 $4
  Pop $4
  Pop $3
  Pop $2
  Pop $1
  Push $0
FunctionEnd

!macro NSIS_HOOK_PREINSTALL
  ; Folder, keys, data and Run are named HOMENAME (installer.nsi), so 2.x is updated in place.

  ; The template waits for the main binary, which here is only the settings window. The resident
  ; is what the shell runs for every link, it is mapped all day, and a locked
  ; linkunbound-shell.exe leaves the install half done with the registration pointing at a file
  ; that was never replaced.
  !insertmacro CloseOwnIfRunning "$INSTDIR\linkunbound-shell.exe" "${PRODUCTNAME}"

  ; 1.x is not a version this one can sit beside. Its installer wrote the browser keys under
  ; HKLM, and its uninstaller deletes the HKCU ones the app itself wrote — which are the very
  ; keys 2.0 writes, so removing 1.4 after this point would take 2.0's registration with it.
  ;
  ; Offered rather than done: somebody trying 2.0 may want 1.4 back. Skipped where nothing can be
  ; asked — an update, or a passive install — and there 2.0 simply takes the keys.
  ${If} $UpdateMode <> 1
  ${AndIf} $PassiveMode <> 1
    Call FindLegacyUninstaller
    Pop $0
    ${If} $0 != ""
      ; Named labels, not relative jumps: the LogicLib blocks around this compile to jumps of
      ; their own, so counting instructions from here is counting something that moves.
      MessageBox MB_YESNO|MB_ICONQUESTION "$(installer_legacy_found)" /SD IDNO IDYES lu_drop_legacy
      Goto lu_legacy_done
      lu_drop_legacy:
        DetailPrint "$(installer_legacy_removing)"
        ; Its resident is the person's process and its uninstaller does not stop it: the file in
        ; use would wait for a reboot to go, its tray icon would sit beside this one, and its Run
        ; value would point at what was deleted.
        nsis_tauri_utils::KillProcessCurrentUser "linkunbound.exe"
        Pop $1
        Sleep 500
        ; ExecShellWait, not ExecWait: that uninstaller was installed for all users and asks for
        ; elevation, which CreateProcess cannot raise — it would fail with no prompt and no word.
        ; And it has to finish before anything below writes a key, because what it deletes on its
        ; way out is what this install is about to put there.
        ; Inno writes the path quoted; ShellExecute wants the file itself.
        StrCpy $1 $0 1
        ${If} $1 == '"'
          StrCpy $0 $0 -1 1
        ${EndIf}
        ClearErrors
        ExecShellWait "open" "$0" "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART"
        ${If} ${Errors}
          DetailPrint "$(installer_legacy_kept)"
        ${EndIf}
      lu_legacy_done:
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; Nothing registers the handler on its own: the resident never writes the registry, and the
  ; settings window only follows keys that are already there — one the person took away stays
  ; away. Without this, a fresh install receives no links at all.
  ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --register' $0
  ${If} $0 <> 0
    DetailPrint "$(installer_register_failed)"
  ${EndIf}

  ; Starting with the session is on by default; an update only re-points an entry that is ours.
  ReadRegStr $R0 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "LinkUnbound"
  ${StrCase} $R0 $R0 "L"
  ${StrLoc} $R1 "$R0" "linkunbound-shell.exe" ">"
  ${If} $R1 != ""
  ${OrIf} $FormerUninstall == ""
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "LinkUnbound" '"$INSTDIR\linkunbound-shell.exe" --hushed'
  ${EndIf}
  ${If} $FormerUninstall == ""
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "LinkUnbound"
  ${EndIf}

  ; And put the resident back. PREINSTALL stopped it to replace the file, the template only ever
  ; relaunches the main binary, and nothing else in the program starts it — so without this every
  ; update ends with no tray icon and no shortcut until the next link happens to arrive.
  ;
  ; RunAsUser, never Exec: run from an installer somebody elevated, the resident would inherit
  ; that token, and its single-instance mutex and its pipe would sit at an integrity level the
  ; processes that actually open links cannot reach. Every click would be dropped in silence.
  ; --hushed because this is not somebody asking for a window.
  nsis_tauri_utils::RunAsUser "$INSTDIR\linkunbound-shell.exe" "--hushed"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; Both, and the settings window first: the template kills it only *after* this hook, and the
  ; single-instance guard makes a second copy hand its arguments to the live one and exit, so
  ; `--unregister` below would be answered by a window that has no idea what to do with it.
  !insertmacro CloseOwnIfRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
  !insertmacro CloseOwnIfRunning "$INSTDIR\linkunbound-shell.exe" "${PRODUCTNAME}"

  ; Windows keeps offering an application whose keys are still there, so the registration is
  ; handed back before the binary that owns it is taken away.
  ;
  ; Not while updating: the installer is about to put the same keys back, and an update has no
  ; business dropping the user's default browser in between.
  ${If} $UpdateMode <> 1
    StrCpy $0 1
    ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
      ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --unregister' $0
    ${EndIf}

    ; Whatever happened above, these do not get to survive. A ProgId left behind still answers
    ; for http and https: the person's UserChoice goes on naming it, its command points at a
    ; binary that is gone, and every link in the system opens nothing at all, with nothing to
    ; say why. Nobody but its owner can put UserChoice back.
    ${If} $0 <> 0
      DetailPrint "$(installer_unregister_fallback)"
      DeleteRegKey HKCU "Software\Classes\LinkUnboundURL"
      DeleteRegKey HKCU "Software\Classes\tabear"
      DeleteRegKey HKCU "Software\Classes\linkunbound"
      DeleteRegKey HKCU "Software\Clients\StartMenuInternet\LinkUnbound"
      DeleteRegKey HKCU "Software\LinkUnbound"
      DeleteRegValue HKCU "Software\RegisteredApplications" "LinkUnbound"

      DeleteRegValue HKCU "Software\Classes\.htm\OpenWithProgIds" "LinkUnboundURL"
      DeleteRegValue HKCU "Software\Classes\.html\OpenWithProgIds" "LinkUnboundURL"
      DeleteRegValue HKCU "Software\Classes\.xhtml\OpenWithProgIds" "LinkUnboundURL"
      DeleteRegValue HKCU "Software\Classes\.xht\OpenWithProgIds" "LinkUnboundURL"
      DeleteRegValue HKCU "Software\Classes\.pdf\OpenWithProgIds" "LinkUnboundURL"
      DeleteRegValue HKCU "Software\Classes\.svg\OpenWithProgIds" "LinkUnboundURL"
      DeleteRegValue HKCU "Software\Classes\.mhtml\OpenWithProgIds" "LinkUnboundURL"
      DeleteRegValue HKCU "Software\Classes\.mht\OpenWithProgIds" "LinkUnboundURL"
      DeleteRegValue HKCU "Software\Classes\.shtml\OpenWithProgIds" "LinkUnboundURL"
      DeleteRegValue HKCU "Software\Classes\.webp\OpenWithProgIds" "LinkUnboundURL"
      DeleteRegValue HKCU "Software\Classes\.avif\OpenWithProgIds" "LinkUnboundURL"
    ${EndIf}

    ; The sign-in entry names the resident being removed; left behind, it runs nothing every
    ; morning, and a later install reads it as a choice already made.
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "LinkUnbound"
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "LinkUnbound"
  ${EndIf}
!macroend

; One by one, and the folder only once nothing else is in it: a file put there by hand stays.
!macro ForgetSettingsIn DIR
  Delete "${DIR}\rules.json"
  Delete "${DIR}\preferences.json"
  Delete "${DIR}\browsers.json"
  Delete "${DIR}\shortcut"
  Delete "${DIR}\theme"
  Delete "${DIR}\locale"
  Delete "${DIR}\edge_warning_dismissed"
  Delete "${DIR}\global_hotkey"
  Delete "${DIR}\picked"
  Delete "${DIR}\apps-seen.json"
  Delete "${DIR}\shortcut-state"
  Delete "${DIR}\shortcut-asked"
  Delete "${DIR}\errors.log"
  Delete "${DIR}\tabear.log"
  Delete "${DIR}\tabear.log.1"
  Delete "${DIR}\runs.json"
  Delete "${DIR}\rules.1x.json"
  Delete "${DIR}\browsers.1x.json"
  Delete "${DIR}\preferences.unread.json"
  Delete "${DIR}\rules.lock"
  Delete "${DIR}\preferences.lock"
  Delete "${DIR}\browsers.lock"
  Delete "${DIR}\update.json"
  Delete "${DIR}\updating.json"
  Delete "${DIR}\feed.json"
  Delete "${DIR}\.sources.json"
  Delete "${DIR}\.sources.lock"
  Delete "${DIR}\.tucked"
  Delete "${DIR}\lives-in.txt"
  Delete "${DIR}\MOVED.txt"
  Delete "${DIR}\*.tmp"
  RMDir /r "${DIR}\icons"
  RMDir /r "${DIR}\earlier"
  RMDir "${DIR}"
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; Rules and browsers are the person's: wanting the program gone is not wanting the choices
  ; gone. Only what the program keeps for itself is swept.
  ${If} $UpdateMode <> 1
    ; The webview's cache holds nothing the person would recognise. Its processes outlive the window
    ; for a moment and hold the files, so it is asked for again until they let go.
    StrCpy $R7 0
    ${Do}
      RMDir /r "$LOCALAPPDATA\${BUNDLEID}"
      ${If} ${FileExists} "$LOCALAPPDATA\${BUNDLEID}\*.*"
        Sleep 500
        IntOp $R7 $R7 + 1
      ${Else}
        ${ExitDo}
      ${EndIf}
    ${LoopUntil} $R7 >= 10

    Delete "$LOCALAPPDATA\${HOMENAME}\update.json"
    Delete "$LOCALAPPDATA\${HOMENAME}\updating.json"

    ; A Store copy reads .tabear, and the folder below until it moves in: neither is ours alone.
    StrCpy $R6 ""
    FindFirst $R5 $R6 "$LOCALAPPDATA\Packages\rgdevment.LinkUnbound-BrowserPicker_*"
    FindClose $R5
    ${If} $R6 == ""
      RMDir /r "$PROFILE\.tabear\icons"
      RMDir /r "$LOCALAPPDATA\${HOMENAME}\icons"

      ; The template's own checkbox deletes ${BUNDLEID} alone. What they were answering about is this.
      ${If} $DeleteAppDataCheckboxState = 1
        !insertmacro ForgetSettingsIn "$PROFILE\.tabear"
        !insertmacro ForgetSettingsIn "$LOCALAPPDATA\${HOMENAME}"
      ${EndIf}
    ${EndIf}
  ${EndIf}
!macroend
