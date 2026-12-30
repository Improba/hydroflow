; Native, unsigned x64 headless trial. Build only from a verified stage.
Unicode true
!include "x64.nsh"
RequestExecutionLevel user
Name "HydroFlow Packaging Trial"
InstallDir "$LOCALAPPDATA\HydroFlowPackagingTrial"
!define APPROOT "$LOCALAPPDATA\HydroFlowPackagingTrial"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\HydroFlowPackagingTrial"
!ifndef PAYLOAD_DIR
  !error "Provide the absolute path to the staged x64 MSVC binaries as PAYLOAD_DIR"
!endif
!ifndef OUTPUT_FILE
  !error "Provide the explicit disposable installer path as OUTPUT_FILE"
!endif
OutFile "${OUTPUT_FILE}"
SetCompressor /SOLID lzma
Page instfiles
UninstPage instfiles

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "This packaging trial requires 64-bit Windows." /SD IDOK
    Abort
  ${EndIf}
  SetShellVarContext current
  SetRegView 64
  StrCmp $INSTDIR "${APPROOT}" +3
    MessageBox MB_ICONSTOP "Use the per-user packaging trial directory." /SD IDOK
    Abort
  ReadRegStr $0 HKCU "${UNINSTALL_KEY}" "UninstallString"
  StrCmp $0 "" +3
    MessageBox MB_ICONSTOP "Remove the previous packaging trial first." /SD IDOK
    Abort
  System::Call 'kernel32::GetFileAttributesW(w "$INSTDIR") i .r0'
  IntCmp $0 -1 +3
    MessageBox MB_ICONSTOP "The per-user trial directory already exists." /SD IDOK
    Abort
FunctionEnd

Section "Headless payload"
  SetOverwrite off
  SetOutPath "$INSTDIR"
  File "${PAYLOAD_DIR}\hydroflow.exe"
  File "${PAYLOAD_DIR}\hydroflow-server.exe"
  File "${PAYLOAD_DIR}\hydroflow-runner.exe"
  File "${PAYLOAD_DIR}\hydroflow-mcp.exe"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "HydroFlow Packaging Trial"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '$\"$INSTDIR\Uninstall.exe$\"'
SectionEnd

Function un.onInit
  SetShellVarContext current
  SetRegView 64
  StrCmp $INSTDIR "${APPROOT}" +3
    MessageBox MB_ICONSTOP "Unexpected packaging trial directory." /SD IDOK
    Abort
  ReadRegStr $0 HKCU "${UNINSTALL_KEY}" "UninstallString"
  StrCmp $0 '$\"$INSTDIR\Uninstall.exe$\"' +3
    MessageBox MB_ICONSTOP "The per-user installation receipt does not match." /SD IDOK
    Abort
  System::Call 'kernel32::GetFileAttributesW(w "$INSTDIR") i .r0'
  IntOp $0 $0 & 0x400
  IntCmp $0 0 +3
    MessageBox MB_ICONSTOP "The packaging trial directory is a reparse point." /SD IDOK
    Abort
FunctionEnd

Section "Uninstall"
  SetOutPath "$TEMP"
  ClearErrors
  Delete "$INSTDIR\hydroflow.exe"
  Delete "$INSTDIR\hydroflow-server.exe"
  Delete "$INSTDIR\hydroflow-runner.exe"
  Delete "$INSTDIR\hydroflow-mcp.exe"
  IfErrors 0 +3
    MessageBox MB_ICONSTOP "Close the packaging trial processes and retry removal." /SD IDOK
    Abort
  Delete "$INSTDIR\Uninstall.exe"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  RMDir "$INSTDIR"
SectionEnd
