Unicode true
!include "MUI2.nsh"
!define APP "Kittycar by xeo"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Kittycar"
!define MUI_ICON "..\launcher\src-tauri\icons\icon.ico"
!define MUI_UNICON "..\launcher\src-tauri\icons\icon.ico"
Name "${APP}"
Caption "${APP} Setup"
OutFile "..\..\Kittycar-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Kittycar"
RequestExecutionLevel user
SetCompressor /SOLID lzma
VIProductVersion "1.4.2.1"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "CompanyName" "xeo"
VIAddVersionKey "FileDescription" "${APP} Setup"
VIAddVersionKey "FileVersion" "1.4.2"
VIAddVersionKey "ProductVersion" "1.4.2"
VIAddVersionKey "LegalCopyright" "Kittycar contributors and upstream authors. GPLv3."
BrandingText "${APP}  1.4.2"
!define MUI_WELCOMEPAGE_TITLE "Kittycar by xeo"
!define MUI_WELCOMEPAGE_TEXT "Install the Radeon Edition for your Windows account.$\r$\n$\r$\nClose Kittycar before updating. Your saves and settings stay in your profile.$\r$\n$\r$\nAfter setup, select your own game folder. Use Runtimes to download the required graphics components. For XeSS frame generation, install Intel XeSS too."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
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
  File "..\..\KIttycar-Launcher.exe"
  File "..\..\kittycar.exe"
  File "..\LICENSE"
  File "..\README.md"
  File "Radeon.ini"
  IfFileExists "$APPDATA\app.kittycar.desktop\data\7952987A\settings.ini" graphics_profile_present
  SetOutPath "$APPDATA\app.kittycar.desktop\data\7952987A"
  File /oname=settings.ini "Radeon.ini"
graphics_profile_present:
  SetOutPath "$INSTDIR\notices"
  File "..\notices\*.txt"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Kittycar by xeo.lnk" "$INSTDIR\Kittycar-Launcher.exe"
  CreateShortcut "$DESKTOP\Kittycar by xeo.lnk" "$INSTDIR\Kittycar-Launcher.exe"
  WriteRegStr HKCU "${KEY}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${KEY}" "Publisher" "xeo"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "1.4.2"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\Kittycar-Launcher.exe"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd
Section "Uninstall"
  SetShellVarContext current
  Delete "$SMPROGRAMS\Kittycar by xeo.lnk"
  Delete "$DESKTOP\Kittycar by xeo.lnk"
  Delete "$INSTDIR\Kittycar-Launcher.exe"
  Delete "$INSTDIR\kittycar.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\Radeon.ini"
  Delete "$INSTDIR\notices\Archivo-OFL.txt"
  Delete "$INSTDIR\notices\libdeflate.txt"
  Delete "$INSTDIR\notices\opus.txt"
  Delete "$INSTDIR\notices\Provenance.txt"
  Delete "$INSTDIR\notices\D3D12MA-LICENSE.txt"
  Delete "$INSTDIR\notices\D3D12MA-NOTICES.txt"
  Delete "$INSTDIR\notices\VI-Ultrawide-CREDITS.txt"
  RMDir "$INSTDIR\notices"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${KEY}"
SectionEnd
