; SPDX-License-Identifier: GPL-3.0-only
; Copyright 2026 UltimatePR Station contributors. Adapted for UPR Terminal.
; Keep the old installation directory when the default new directory was selected.
; No user data or installed files are deleted by this migration.
; Tauri's upgrade page selects "uninstall first" by default. For an older
; current-user NSIS installation, select the in-place option instead. Keep
; Tauri's normal choices for a same-version reinstall or a downgrade.
; Numeric language IDs are needed because hooks load before MUI_LANGUAGE.
LangString uprDataRemovalFailed 1033 "Some UPR application data could not be removed. Close UPR Terminal and check the UltimatePR Station folders in AppData before reinstalling."
LangString uprDataRemovalFailed 1045 "Nie udało się usunąć wszystkich danych UPR. Zamknij UPR Terminal i sprawdź foldery UltimatePR Station w AppData przed ponowną instalacją."
!macro NSIS_HOOK_PREFINISHPAGE
Function .onGUIInit
  Push $R0
  Push $R1
  ReadRegStr $R0 HKCU "${UNINSTKEY}" "DisplayVersion"
  ${If} $R0 != ""
    nsis_tauri_utils::SemverCompare "${VERSION}" $R0
    Pop $R1
    ${If} $R1 = 1
      StrCpy $ReinstallPageCheck 2
    ${EndIf}
  ${EndIf}
  Pop $R1
  Pop $R0
FunctionEnd
!macroend

!macro NSIS_HOOK_PREINSTALL
  Push $R0
  Push $R1
  ${If} $INSTDIR == "$LOCALAPPDATA\UPR Terminal"
    ReadRegStr $R0 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\UltimatePR Station" "InstallLocation"
    StrCpy $R1 $R0 1
    ${If} $R1 == '$\"'
      StrCpy $R0 $R0 -1 1
    ${EndIf}
    ${If} $R0 != ""
      IfFileExists "$R0\${MAINBINARYNAME}.exe" 0 +2
        StrCpy $INSTDIR $R0
    ${EndIf}
  ${EndIf}
  ; Tauri sets OUTDIR before this hook. Keep extraction in the selected/migrated directory.
  SetOutPath "$INSTDIR"
  Pop $R1
  Pop $R0
!macroend

!macro NSIS_HOOK_POSTINSTALL
  Push $R0
  Push $R1
  ReadRegStr $R0 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\UltimatePR Station" "InstallLocation"
  StrCpy $R1 $R0 1
  ${If} $R1 == '$\"'
    StrCpy $R0 $R0 -1 1
  ${EndIf}
  ${If} $R0 == $INSTDIR
    DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\UltimatePR Station"
  ${EndIf}
  !insertmacro IsShortcutTarget "$DESKTOP\UltimatePR Station.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
  Pop $R0
  ${If} $R0 == 1
    Delete "$DESKTOP\UltimatePR Station.lnk"
  ${EndIf}
  !insertmacro IsShortcutTarget "$SMPROGRAMS\UltimatePR Station.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
  Pop $R0
  ${If} $R0 == 1
    Delete "$SMPROGRAMS\UltimatePR Station.lnk"
  ${EndIf}
  Pop $R1
  Pop $R0
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "UltimatePR Station"
  ${EndIf}
!macroend

; Tauri removes the BUNDLEID WebView folders itself. The radio profile uses
; the historical product name instead. Never purge it during an upgrade.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    Push $R0
    SetShellVarContext current
    RmDir /r "$APPDATA\UltimatePR Station"
    RmDir /r "$LOCALAPPDATA\UltimatePR Station"
    IfFileExists "$APPDATA\UltimatePR Station\*.*" upr_data_removal_failed
    IfFileExists "$LOCALAPPDATA\UltimatePR Station\*.*" upr_data_removal_failed
    ; A reset marker prevents importing a surviving legacy profile on reinstall.
    ; Only app-owned paths are removed; --config and external YAPP paths stay intact.
    CreateDirectory "$APPDATA\UltimatePR Station"
    ClearErrors
    FileOpen $R0 "$APPDATA\UltimatePR Station\station.conf.setup-required" w
    IfErrors upr_data_removal_failed
    FileWrite $R0 "first-run setup required$\r$\n"
    FileClose $R0
    IfErrors upr_data_removal_failed
    Goto upr_data_removal_done
    upr_data_removal_failed:
      SetErrorLevel 1
      MessageBox MB_OK|MB_ICONEXCLAMATION "$(uprDataRemovalFailed)" /SD IDOK
    upr_data_removal_done:
    Pop $R0
  ${EndIf}
!macroend
