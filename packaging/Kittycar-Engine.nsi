Unicode true
!include "MUI2.nsh"
!define APP "Kittycar by xeo"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\KittycarEngineEdition"
!define MUI_ICON "..\launcher\src-tauri\icons\icon.ico"
!define MUI_UNICON "..\launcher\src-tauri\icons\icon.ico"
Name "${APP}"
Caption "${APP} Setup"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\Kittycar-Engine"
RequestExecutionLevel user
SetCompressor /SOLID lzma
VIProductVersion "1.4.3.2"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "CompanyName" "xeo"
VIAddVersionKey "FileDescription" "Kittycar Setup"
VIAddVersionKey "FileVersion" "1.4.3.2"
VIAddVersionKey "LegalCopyright" "Kittycar and upstream contributors. GPLv3."
BrandingText "${APP}"

!define MUI_WELCOMEPAGE_TEXT "Close Kittycar before installing or updating.$\r$\n$\r$\nSetup includes the launcher, engine and shaders. Choose your game folder and install the required components in Runtimes after setup."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${PAYLOAD}\LICENSE"
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\Kittycar-Launcher.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch Kittycar"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "${PAYLOAD}\Kittycar-Launcher.exe"
  File "${PAYLOAD}\LICENSE"
  File /oname=Readme.md "engine-readme.md"
  SetOutPath "$INSTDIR\licenses"
  File /r "${PAYLOAD}\licenses\*"
  SetOutPath "$INSTDIR"
  IfFileExists "$INSTDIR\kittycar-engine.txt" 0 ship_engine
  IfFileExists "$INSTDIR\kittycar.exe" engine_ready ship_engine
ship_engine:
  File "${PAYLOAD}\kittycar.exe"
  SetOutPath "$INSTDIR\shader-replace"
  File /r "${PAYLOAD}\shader-replace\*"
  SetOutPath "$INSTDIR"
  File "kittycar-engine.txt"
engine_ready:
  SetOverwrite off
  File /oname=launcher-config.json "engine-config.json"
  SetOutPath "$INSTDIR\data\7952987A"
  File /oname=settings.ini "engine-shadows.ini"
  SetOverwrite on
  SetOutPath "$INSTDIR"

!ifndef SMOKE
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Kittycar by xeo.lnk" "$INSTDIR\Kittycar-Launcher.exe"
  CreateShortcut "$DESKTOP\Kittycar by xeo.lnk" "$INSTDIR\Kittycar-Launcher.exe"
  WriteRegStr HKCU "${KEY}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${KEY}" "Publisher" "xeo"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "1.4.3.2"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\Kittycar-Launcher.exe"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
!endif
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$SMPROGRAMS\Kittycar by xeo.lnk"
  Delete "$DESKTOP\Kittycar by xeo.lnk"
  Delete "$INSTDIR\Kittycar-Launcher.exe"
  Delete "$INSTDIR\kittycar.exe"
  Delete "$INSTDIR\kittycar-engine.txt"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\Readme.md"
  Delete "$INSTDIR\Uninstall.exe"
  DeleteRegKey HKCU "${KEY}"
  RMDir "$INSTDIR"
SectionEnd
