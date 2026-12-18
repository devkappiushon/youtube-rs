; NSIS Modern UI 2 installer for youtube-rs (per-user install, no UAC admin required).
; Built in CI with: makensis /DVERSION=0.5.0-beta.1 /DSTAGE_DIR=dist\stage packaging\windows\installer.nsi

!include "MUI2.nsh"
!include "FileFunc.nsh"

!ifndef VERSION
  !error "Pass the Cargo package version with /DVERSION"
!endif
!ifndef STAGE_DIR
  !define STAGE_DIR "..\..\dist\stage"
!endif

Name "youtube-rs ${VERSION}"
OutFile "..\..\youtube-rs-setup-x86_64.exe"
Unicode True
InstallDir "$LOCALAPPDATA\Programs\youtube-rs"
InstallDirRegKey HKCU "Software\youtube-rs" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define MUI_ICON "..\..\assets\icon\icon.ico"
!define MUI_UNICON "..\..\assets\icon\icon.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\youtube-rs.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch youtube-rs"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "youtube-rs (required)" SecMain
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "${STAGE_DIR}\youtube-rs.exe"
  File "${STAGE_DIR}\libmpv-2.dll"
  File "${STAGE_DIR}\LICENSE"
  File "${STAGE_DIR}\THIRD_PARTY.md"
  File "${STAGE_DIR}\THIRD_PARTY.txt"

  WriteRegStr HKCU "Software\youtube-rs" "InstallDir" "$INSTDIR"

  ; Start Menu shortcuts
  CreateDirectory "$SMPROGRAMS\youtube-rs"
  CreateShortcut "$SMPROGRAMS\youtube-rs\youtube-rs.lnk" "$INSTDIR\youtube-rs.exe" "" "$INSTDIR\youtube-rs.exe" 0
  CreateShortcut "$SMPROGRAMS\youtube-rs\Uninstall youtube-rs.lnk" "$INSTDIR\Uninstall.exe"

  ; Add/Remove Programs registration
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\youtube-rs" "DisplayName" "youtube-rs"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\youtube-rs" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\youtube-rs" "Publisher" "manish0467"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\youtube-rs" "DisplayIcon" "$INSTDIR\youtube-rs.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\youtube-rs" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\youtube-rs" "EstimatedSize" "$0"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\youtube-rs" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\youtube-rs" "NoRepair" 1
SectionEnd

Section "Desktop Shortcut" SecDesktop
  CreateShortcut "$DESKTOP\youtube-rs.lnk" "$INSTDIR\youtube-rs.exe" "" "$INSTDIR\youtube-rs.exe" 0
SectionEnd

Section "Uninstall"
  Delete "$DESKTOP\youtube-rs.lnk"
  Delete "$SMPROGRAMS\youtube-rs\youtube-rs.lnk"
  Delete "$SMPROGRAMS\youtube-rs\Uninstall youtube-rs.lnk"
  RMDir "$SMPROGRAMS\youtube-rs"
  Delete "$INSTDIR\youtube-rs.exe"
  Delete "$INSTDIR\libmpv-2.dll"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\THIRD_PARTY.md"
  Delete "$INSTDIR\THIRD_PARTY.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\youtube-rs"
  DeleteRegKey HKCU "Software\youtube-rs"
SectionEnd
