; Optional NSIS page for downloading the educational mode pack.
; Included via bundle.windows.nsis.installerHooks in tauri.conf.json.
; Tauri expands NSIS_HOOK_PREFINISHPAGE at top level right between INSTFILES and FINISH.

!macro NSIS_HOOK_PREFINISHPAGE
  Var LearnDialog
  Var LearnCheckbox
  Var LearnLabel
  Var LearnState
  Var LearnDir
  Var LearnPack
  Var LearnTemp
  Var LearnBackup
  Var LearnExit

  Page custom LearnPage LearnPageLeave

  Function LearnPage
    IfSilent 0 +2
      Abort
    ${If} $PassiveMode = 1
      Abort
    ${EndIf}

    !insertmacro MUI_HEADER_TEXT "Educational mode" "Optional learning pack"

    nsDialogs::Create 1018
    Pop $LearnDialog
    ${If} $LearnDialog == error
      Abort
    ${EndIf}

    ${NSD_CreateCheckbox} 0 10u 100% 12u "Download educational mode"
    Pop $LearnCheckbox
    ${If} ${FileExists} "$LOCALAPPDATA\${BUNDLEID}\learning\learning-pack.json"
      ${NSD_Check} $LearnCheckbox
    ${EndIf}

    ${NSD_CreateLabel} 12u 28u 95% 40u "Optional small file from GitHub for learning Git, prompts, and working with agents. You can also download it later in Settings."
    Pop $LearnLabel

    nsDialogs::Show
  FunctionEnd

  Function LearnPageLeave
    ${NSD_GetState} $LearnCheckbox $LearnState
    ${If} $LearnState != ${BST_CHECKED}
      Return
    ${EndIf}

    ${IfNot} ${FileExists} "$SYSDIR\curl.exe"
      MessageBox MB_OK|MB_ICONINFORMATION "OvertureOrchestra is installed, but curl.exe was not found. You can download educational mode later in Settings."
      Return
    ${EndIf}

    StrCpy $LearnDir "$LOCALAPPDATA\${BUNDLEID}\learning"
    StrCpy $LearnPack "$LearnDir\learning-pack.json"
    StrCpy $LearnTemp "$LearnDir\learning-pack.json.tmp"
    StrCpy $LearnBackup "$LearnDir\learning-pack.json.bak"

    CreateDirectory "$LearnDir"
    Delete "$LearnTemp"

    nsExec::Exec '"$SYSDIR\curl.exe" -fsSL --max-time 60 -o "$LearnTemp" "https://github.com/stasiron/overture-orchestra/releases/download/v${VERSION}/learning-pack.json"'
    Pop $LearnExit

    ${If} $LearnExit == "0"
    ${AndIf} ${FileExists} "$LearnTemp"
      Delete "$LearnBackup"
      ${If} ${FileExists} "$LearnPack"
        Rename "$LearnPack" "$LearnBackup"
      ${EndIf}
      ClearErrors
      Rename "$LearnTemp" "$LearnPack"
      ${If} ${Errors}
        Delete "$LearnTemp"
        ${If} ${FileExists} "$LearnBackup"
          Rename "$LearnBackup" "$LearnPack"
        ${EndIf}
        MessageBox MB_OK|MB_ICONINFORMATION "OvertureOrchestra is installed, but the educational mode pack could not be saved. You can download it later in Settings."
      ${Else}
        Delete "$LearnBackup"
      ${EndIf}
    ${Else}
      Delete "$LearnTemp"
      MessageBox MB_OK|MB_ICONINFORMATION "OvertureOrchestra is installed, but the educational mode pack could not be downloaded. You can download it later in Settings."
    ${EndIf}
  FunctionEnd
!macroend
