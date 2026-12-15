Unicode true
!include "LogicLib.nsh"
!include "x64.nsh"
RequestExecutionLevel user
AllowSkipFiles off
Name "Weedout"
OutFile "candidate.exe"
SetCompressor zlib
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Weedout"
VIAddVersionKey "FileDescription" "Weedout Setup"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Weedout contributors"
!define ROOT "$LOCALAPPDATA\Programs\Weedout"
!define ARP "Software\Microsoft\Windows\CurrentVersion\Uninstall\gg.c3d.weedout"
!define LINK "$SMPROGRAMS\Weedout.lnk"

Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

!define WEBVIEW "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
!define VC "Software\Microsoft\VisualStudio\14.0\VC\Runtimes\x64"

Function CheckRuntime
  ClearErrors
  ReadRegDWORD $0 HKLM "${VC}" "Installed"
  ReadRegDWORD $1 HKLM "${VC}" "Major"
  ReadRegDWORD $2 HKLM "${VC}" "Minor"
  IfErrors missing
  ${If} $0 == 1
  ${AndIf} $1 == 14
  ${AndIf} $2 >= ${VC_MINOR}
    Return
  ${EndIf}
missing:
  StrCpy $0 0
FunctionEnd

Function .onInit
  ${IfNot} ${IsNativeAMD64}
    MessageBox MB_ICONSTOP "Weedout requires Windows x64."
    Abort
  ${EndIf}
  MessageBox MB_OKCANCEL "Save your work and close Weedout. Install or replace Weedout for your account?" IDOK webview
  Abort
webview:
  ; The 32-bit NSIS stub reads the machine EdgeUpdate key in WOW6432Node.
  ReadRegStr $0 HKLM "${WEBVIEW}" "pv"
  ReadRegStr $1 HKCU "${WEBVIEW}" "pv"
  ${If} $0 <= 0
  ${AndIf} $1 <= 0
    MessageBox MB_RETRYCANCEL "Install Microsoft WebView2 Evergreen Runtime from developer.microsoft.com/microsoft-edge/webview2/ and retry." IDRETRY webview
    Abort
  ${EndIf}
  ClearErrors
FunctionEnd

Function RuntimeInstalled
  Call CheckRuntime
  ${If} $0 != 1
    SetRegView 64
    Call CheckRuntime
    SetRegView 32
  ${EndIf}
  ClearErrors
FunctionEnd

Function EnsureRuntime
  Call RuntimeInstalled
  StrCmp $0 1 ready
  MessageBox MB_OKCANCEL|MB_ICONINFORMATION "Weedout needs Microsoft Visual C++ Redistributable (x64) 14.${VC_MINOR} or later. Download and install it from Microsoft for all users? Windows may ask for administrator approval." /SD IDCANCEL IDOK download
  Abort
download:
  InitPluginsDir
  File "/oname=$PLUGINSDIR\vcredist.ps1" "vcredist.ps1"
retry:
  DetailPrint "Downloading and installing Microsoft Visual C++ Redistributable (x64)..."
  ClearErrors
  ExecWait '"$SYSDIR\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -WindowStyle Hidden -File "$PLUGINSDIR\vcredist.ps1"' $3
  IfErrors failed
  ${If} $3 == 3010
  ${OrIf} $3 == 1641
    MessageBox MB_ICONINFORMATION "Restart Windows to finish installing Visual C++, then run Weedout Setup again." /SD IDOK
    Abort
  ${EndIf}
  ; A concurrent install or a newer version can also satisfy the requirement.
  Call RuntimeInstalled
  StrCmp $0 1 ready
failed:
  MessageBox MB_RETRYCANCEL "Could not confirm Visual C++ (x64) 14.${VC_MINOR} or later. Check your connection and administrator approval, or install it from https://aka.ms/vc14/vc_redist.x64.exe and retry." /SD IDCANCEL IDRETRY recheck
  Abort
recheck:
  Call RuntimeInstalled
  StrCmp $0 1 ready retry
ready:
  ClearErrors
FunctionEnd

; Probe the installed image for exclusive write access without changing it.
!macro RequireClosed
retry:
  IfFileExists "$INSTDIR\app\weedout.exe" 0 ready
  System::Call 'kernel32::CreateFileW(w "$INSTDIR\app\weedout.exe", i 0x40000000, i 0, p 0, i 3, i 0, p 0) p.r0'
  ${If} $0 == -1
    MessageBox MB_RETRYCANCEL "Save your work, close Weedout and retry. If this continues, check folder permissions." IDRETRY retry
    Abort
  ${EndIf}
  System::Call 'kernel32::CloseHandle(p r0)'
ready:
  ClearErrors
!macroend

!macro Preflight
  InitPluginsDir
  File "/oname=$PLUGINSDIR\ownership.ps1" "ownership.ps1"
  ReadRegStr $0 HKCU "${ARP}" "InstallLocation"
  StrCmp $0 "$INSTDIR" 0 conflict
  ReadRegStr $0 HKCU "${ARP}" "UninstallString"
  StrCmp $0 '"$INSTDIR\Uninstall.exe"' 0 conflict
  !insertmacro Ownership Check
  Goto readyToChange
policy:
  MessageBox MB_ICONSTOP "Cannot start Windows PowerShell. Check with your administrator." /SD IDOK
  SetErrorLevel 2
  Quit
conflict:
  MessageBox MB_ICONSTOP "Cannot confirm ownership. Check Installed apps, the Weedout folder, Start shortcut and Windows PowerShell policy." /SD IDOK
  SetErrorLevel 2
  Quit
readyToChange:
  !insertmacro RequireClosed
!macroend

!macro Ownership Mode
  ClearErrors
  ExecWait '"$SYSDIR\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -WindowStyle Hidden -File "$PLUGINSDIR\ownership.ps1" ${Mode} "$INSTDIR" "${LINK}" "$PLUGINSDIR\stage"' $0
  IfErrors policy
  ${If} $0 == 3
    MessageBox MB_ICONSTOP "Could not install the files or Start shortcut. Check disk space and permissions, close Weedout and run Setup again." /SD IDOK
    Abort
  ${EndIf}
  StrCmp $0 0 0 conflict
!macroend

Section
  Call EnsureRuntime
  SetShellVarContext current
  StrCpy $INSTDIR "${ROOT}"
  ClearErrors
  EnumRegValue $0 HKCU "${ARP}" 0
  IfErrors fresh
  !insertmacro Preflight
  StrCpy $9 Update
  Goto install
fresh:
  InitPluginsDir
  File "/oname=$PLUGINSDIR\ownership.ps1" "ownership.ps1"
  !insertmacro Ownership Fresh
  StrCpy $9 Install
install:
  SetOutPath "$PLUGINSDIR\stage\app"
  IfErrors 0 +2
  Abort "Check folder permissions and run Setup again."
  File "app\*"
  IfErrors 0 +2
  Abort "Could not write application files. Free up space and run Setup again."
  WriteUninstaller "$PLUGINSDIR\stage\Uninstall.exe"
  ${If} ${Errors}
    MessageBox MB_ICONSTOP "Could not write Uninstall.exe. Check temporary folder permissions and free space, then run Setup again." /SD IDOK
    Abort
  ${EndIf}
  SetOutPath "$TEMP"
  !insertmacro Ownership $9
register:
  ClearErrors
  WriteRegStr HKCU "${ARP}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${ARP}" "DisplayName" "Weedout"
  WriteRegStr HKCU "${ARP}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${ARP}" "DisplayIcon" "$INSTDIR\app\weedout.exe"
  WriteRegStr HKCU "${ARP}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${ARP}" "NoModify" 1
  WriteRegDWORD HKCU "${ARP}" "NoRepair" 1
  IfErrors 0 registered
  MessageBox MB_RETRYCANCEL "Weedout files were installed but registration in Installed apps failed. Check registry permissions and retry." /SD IDCANCEL IDRETRY register
  Abort "Registration incomplete. Check the Weedout folder, Start shortcut and Installed apps before running Setup again."
registered:
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  StrCpy $INSTDIR "${ROOT}"
  !insertmacro Preflight
  !include "remove.nsh"
  IfErrors 0 +2
  Abort "Close Weedout and retry removal from Installed apps."
  Delete "${LINK}"
  IfErrors 0 +2
  Abort "Could not remove the Start shortcut. Check permissions and retry."
  DeleteRegKey HKCU "${ARP}"
  IfErrors 0 +2
  Abort "Could not remove the Installed apps entry. Check permissions and retry."
  Delete "$INSTDIR\ownership.json"
  IfErrors 0 +2
  Abort "Could not remove ownership.json. Check folder permissions."
  Delete "$INSTDIR\Uninstall.exe"
  IfErrors 0 +2
  Abort "Could not remove Uninstall.exe. Check folder permissions."
  RMDir "$INSTDIR\app"
  RMDir "$INSTDIR"
SectionEnd
