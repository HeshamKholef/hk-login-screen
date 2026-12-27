; HK Login Screen 1.2.0 - Windows Setup (NSIS / Modern UI 2)
; Per-user install (no admin) to %LOCALAPPDATA%\HKLoginScreen by default.
; Clean-replaces the old app in the install folder; preserves
; %APPDATA%\HKLoginScreen (settings, staged photos, saved previous
; lock picture) across install/upgrade/uninstall, and never changes
; the current lock screen picture.
; Wizard shape mirrors HK Live Wallpaper v2: Welcome -> License
; (agree checkbox) -> Readme -> Location -> Progress -> Finish.
;
; Build (Linux or Windows):
;   makensis -DPAYLOAD_DIR=<dir with HKLoginScreen.exe + HKLoginScreen.ico> \
;            -DTEXT_DIR=<dir with LICENSE.txt + README.txt> \
;            -DOUTFILE=<path to HKLoginScreen-Setup-1.2.0.exe> \
;            HKLoginScreen.nsi
; Silent install:  HKLoginScreen-Setup-1.2.0.exe /S  [/D=C:\Folder]  (/D last)
;
; Made with ❤️ by HotShells WSP · Website: https://www.hotshells.net

Unicode True
RequestExecutionLevel user
ManifestDPIAware True
SetCompressor /SOLID lzma
SetCompressorDictSize 64

!ifndef PAYLOAD_DIR
  !define PAYLOAD_DIR "payload"
!endif
!ifndef TEXT_DIR
  !define TEXT_DIR "."
!endif
!ifndef OUTFILE
  !define OUTFILE "HKLoginScreen-Setup-1.2.0.exe"
!endif

!define APP_NAME "HK Login Screen"
!define APP_VERSION "1.2.0"
!define APP_PUBLISHER "HotShells WSP"
!define APP_URL "https://www.hotshells.net"
!define APP_EXE "HKLoginScreen.exe"
!define APP_ICON "HKLoginScreen-1.2.0.ico"
!define FOOTER "Made with ❤️ by HotShells WSP · Website: https://www.hotshells.net"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\HKLoginScreen"
!define APP_KEY "Software\HKLoginScreen"

Name "${APP_NAME} ${APP_VERSION}"
Caption "${APP_NAME} ${APP_VERSION} Setup"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\HKLoginScreen"
InstallDirRegKey HKCU "${APP_KEY}" "InstallDir"
BrandingText "${FOOTER}"
ShowInstDetails show
ShowUnInstDetails show

VIProductVersion "1.2.0.0"
VIAddVersionKey /LANG=1033 "ProductName" "${APP_NAME}"
VIAddVersionKey /LANG=1033 "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey /LANG=1033 "FileDescription" "${APP_NAME} ${APP_VERSION} Setup"
VIAddVersionKey /LANG=1033 "FileVersion" "${APP_VERSION}"
VIAddVersionKey /LANG=1033 "ProductVersion" "${APP_VERSION}"
VIAddVersionKey /LANG=1033 "LegalCopyright" "Copyright (c) 2026 ${APP_PUBLISHER}"
VIAddVersionKey /LANG=1033 "OriginalFilename" "HKLoginScreen-Setup-1.2.0.exe"

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"

!define MUI_ABORTWARNING
!define MUI_ICON "${PAYLOAD_DIR}/HKLoginScreen.ico"
!define MUI_UNICON "${PAYLOAD_DIR}/HKLoginScreen.ico"

!define MUI_WELCOMEPAGE_TITLE "Welcome to the ${APP_NAME} ${APP_VERSION} Setup Wizard"
!define MUI_WELCOMEPAGE_TEXT "This wizard will install ${APP_NAME} ${APP_VERSION} on your computer.$\r$\n$\r$\nIt is a per-user install: no administrator rights are needed, and Desktop + Start Menu shortcuts are created for your account only.$\r$\n$\r$\nUpgrading clean-replaces the old app files. Your settings and saved previous lock picture (%APPDATA%\HKLoginScreen) are kept, and your current lock screen picture is not changed.$\r$\n$\r$\nIt is recommended that you close ${APP_NAME} before continuing; Setup will close it for you if it is running.$\r$\n$\r$\nClick Next to continue.$\r$\n$\r$\n${FOOTER}"
!insertmacro MUI_PAGE_WELCOME

!define MUI_PAGE_HEADER_TEXT "License Agreement"
!define MUI_PAGE_HEADER_SUBTEXT "Please review the license and copyright terms before installing ${APP_NAME}."
!define MUI_LICENSEPAGE_TEXT_TOP "Please read the following license and copyright terms carefully. If you accept them, tick the agreement box below and click Next."
!define MUI_LICENSEPAGE_TEXT_BOTTOM "${FOOTER}"
!define MUI_LICENSEPAGE_CHECKBOX
!define MUI_LICENSEPAGE_CHECKBOX_TEXT "I agree to the license terms and copyright notices above"
!insertmacro MUI_PAGE_LICENSE "${TEXT_DIR}/LICENSE.txt"

!define MUI_PAGE_HEADER_TEXT "Readme"
!define MUI_PAGE_HEADER_SUBTEXT "Please read this information before continuing."
!define MUI_LICENSEPAGE_TEXT_TOP "What ${APP_NAME} does, where it installs, what it keeps, and how to uninstall it:"
!define MUI_LICENSEPAGE_TEXT_BOTTOM "${FOOTER}"
!insertmacro MUI_PAGE_LICENSE "${TEXT_DIR}/README.txt"

!define MUI_PAGE_HEADER_TEXT "Choose Install Location"
!define MUI_PAGE_HEADER_SUBTEXT "Choose the folder in which to install ${APP_NAME}."
!define MUI_DIRECTORYPAGE_TEXT_TOP "Setup will install ${APP_NAME} in the following folder. The default is per-user (%LOCALAPPDATA%\HKLoginScreen) and needs no administrator rights. Upgrading clean-replaces the old app files in this folder, so do not store your own files there. Your settings (%APPDATA%\HKLoginScreen) are kept either way.$\r$\n$\r$\nTo install in a different folder, click Browse and select another folder. Click Next to continue."
!define MUI_DIRECTORYPAGE_TEXT_DESTINATION "Destination Folder"
!insertmacro MUI_PAGE_DIRECTORY

!define MUI_PAGE_HEADER_TEXT "Installing"
!define MUI_PAGE_HEADER_SUBTEXT "Please wait while ${APP_NAME} ${APP_VERSION} is being installed."
!insertmacro MUI_PAGE_INSTFILES

!define MUI_FINISHPAGE_TITLE "Completing the ${APP_NAME} ${APP_VERSION} Setup Wizard"
!define MUI_FINISHPAGE_TEXT "${APP_NAME} ${APP_VERSION} has been installed on your computer.$\r$\n$\r$\nDesktop and Start Menu shortcuts have been created, and the app is registered in Windows Settings > Apps, where it can be uninstalled. Your settings were kept and your lock screen picture was not changed.$\r$\n$\r$\nClick Finish to close this wizard.$\r$\n$\r$\n${FOOTER}"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${APP_NAME} now"
!define MUI_FINISHPAGE_SHOWREADME "$INSTDIR\README.txt"
!define MUI_FINISHPAGE_SHOWREADME_TEXT "View the Readme"
!define MUI_FINISHPAGE_LINK "${APP_URL}"
!define MUI_FINISHPAGE_LINK_LOCATION "${APP_URL}"
!define MUI_FINISHPAGE_NOREBOOTSUPPORT
!insertmacro MUI_PAGE_FINISH

!define MUI_UNWELCOMEPAGE_TITLE "Welcome to the ${APP_NAME} Uninstall Wizard"
!define MUI_UNWELCOMEPAGE_TEXT "This wizard will uninstall ${APP_NAME} from your computer.$\r$\n$\r$\nYour settings (%APPDATA%\HKLoginScreen) will be kept, and your lock screen picture will be left exactly as it is.$\r$\n$\r$\nClick Next to continue.$\r$\n$\r$\n${FOOTER}"
!insertmacro MUI_UNPAGE_WELCOME
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!define MUI_UNFINISHPAGE_TITLE "Completing the ${APP_NAME} Uninstall Wizard"
!define MUI_UNFINISHPAGE_TEXT "${APP_NAME} has been uninstalled from your computer.$\r$\n$\r$\nYour settings (%APPDATA%\HKLoginScreen) were kept and your lock screen picture was left as it is.$\r$\n$\r$\n${FOOTER}"
!insertmacro MUI_UNPAGE_FINISH

!insertmacro MUI_LANGUAGE "English"

Var HadOldInstall

; Sets $0 to "bad" if $INSTDIR is a place Setup must never clean-replace.
Function CheckInstDir
  StrCpy $0 "ok"
  StrLen $1 $INSTDIR
  ${If} $1 <= 3
    StrCpy $0 "bad" ; drive root or empty
  ${EndIf}
  ${If} $INSTDIR == $WINDIR
  ${OrIf} $INSTDIR == $SYSDIR
  ${OrIf} $INSTDIR == $PROGRAMFILES
  ${OrIf} $INSTDIR == $PROGRAMFILES64
  ${OrIf} $INSTDIR == $LOCALAPPDATA
  ${OrIf} $INSTDIR == $APPDATA
  ${OrIf} $INSTDIR == $PROFILE
  ${OrIf} $INSTDIR == $DESKTOP
  ${OrIf} $INSTDIR == $DOCUMENTS
    StrCpy $0 "bad"
  ${EndIf}
FunctionEnd

Function un.CheckInstDir
  StrCpy $0 "ok"
  StrLen $1 $INSTDIR
  ${If} $1 <= 3
    StrCpy $0 "bad"
  ${EndIf}
  ${If} $INSTDIR == $WINDIR
  ${OrIf} $INSTDIR == $SYSDIR
  ${OrIf} $INSTDIR == $PROGRAMFILES
  ${OrIf} $INSTDIR == $PROGRAMFILES64
  ${OrIf} $INSTDIR == $LOCALAPPDATA
  ${OrIf} $INSTDIR == $APPDATA
  ${OrIf} $INSTDIR == $PROFILE
  ${OrIf} $INSTDIR == $DESKTOP
  ${OrIf} $INSTDIR == $DOCUMENTS
    StrCpy $0 "bad"
  ${EndIf}
FunctionEnd

Function .onInit
  SetShellVarContext current
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "${APP_NAME} ${APP_VERSION} requires 64-bit Windows."
    Abort
  ${EndIf}
FunctionEnd

Function .onVerifyInstDir
  Call CheckInstDir
  ${If} $0 == "bad"
    Abort
  ${EndIf}
FunctionEnd

Function un.onInit
  SetShellVarContext current
FunctionEnd

Section "Install" SecInstall
  SetShellVarContext current
  SetOverwrite on

  Call CheckInstDir
  ${If} $0 == "bad"
    MessageBox MB_OK|MB_ICONSTOP "Setup cannot install into $INSTDIR.$\r$\n$\r$\nPlease choose the default folder (%LOCALAPPDATA%\HKLoginScreen) or another normal folder."
    Abort "Invalid install folder: $INSTDIR"
  ${EndIf}

  DetailPrint "Installing ${APP_NAME} ${APP_VERSION} to $INSTDIR"
  DetailPrint "Your lock screen picture and settings will not be touched."

  DetailPrint "Closing ${APP_NAME} if it is running..."
  nsExec::Exec 'taskkill /IM HKLoginScreen.exe /F'
  Pop $0
  Sleep 1000

  DetailPrint "Removing old shortcuts..."
  Delete "$DESKTOP\HK Login Screen.lnk"
  Delete "$SMPROGRAMS\HK Login Screen.lnk"
  Delete "$PROFILE\Desktop\HK Login Screen.lnk"
  Delete "$APPDATA\Microsoft\Windows\Start Menu\Programs\HK Login Screen.lnk"
  ReadEnvStr $0 "OneDrive"
  ${If} $0 != ""
    Delete "$0\Desktop\HK Login Screen.lnk"
  ${EndIf}

  ; Clean-replace only the default folder or a folder that clearly
  ; holds an old install; otherwise remove only known app files.
  StrCpy $HadOldInstall "0"
  ${If} ${FileExists} "$INSTDIR\${APP_EXE}"
  ${OrIf} ${FileExists} "$INSTDIR\Uninstall.exe"
  ${OrIf} ${FileExists} "$INSTDIR\HKLoginScreen.ico"
    StrCpy $HadOldInstall "1"
  ${EndIf}
  ${If} $INSTDIR == "$LOCALAPPDATA\HKLoginScreen"
  ${OrIf} $HadOldInstall == "1"
    DetailPrint "Clean-replacing the old install in $INSTDIR ..."
    RMDir /r "$INSTDIR"
  ${Else}
    Delete "$INSTDIR\${APP_EXE}"
    Delete "$INSTDIR\HKLoginScreen.ico"
    Delete "$INSTDIR\${APP_ICON}"
    Delete "$INSTDIR\README.txt"
    Delete "$INSTDIR\LICENSE.txt"
    Delete "$INSTDIR\Uninstall.exe"
  ${EndIf}

  DetailPrint "Copying ${APP_NAME} files..."
  SetOutPath "$INSTDIR"
  File "${PAYLOAD_DIR}/HKLoginScreen.exe"
  File "${PAYLOAD_DIR}/HKLoginScreen.ico"
  ; Versioned icon name busts the Windows icon cache on upgrade.
  File "/oname=${APP_ICON}" "${PAYLOAD_DIR}/HKLoginScreen.ico"
  File "${TEXT_DIR}/README.txt"
  File "${TEXT_DIR}/LICENSE.txt"

  DetailPrint "Creating Desktop and Start Menu shortcuts..."
  CreateShortCut "$DESKTOP\HK Login Screen.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_ICON}" 0 SW_SHOWNORMAL "" "${APP_NAME}"
  CreateShortCut "$SMPROGRAMS\HK Login Screen.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_ICON}" 0 SW_SHOWNORMAL "" "${APP_NAME}"

  DetailPrint "Registering ${APP_NAME} in Windows Apps..."
  WriteRegStr HKCU "${APP_KEY}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${APP_KEY}" "Version" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${APP_ICON}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "URLInfoAbout" "${APP_URL}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "HelpLink" "${APP_URL}"
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" 8000
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  nsExec::Exec 'ie4uinit.exe -show'
  Pop $0

  DetailPrint "${APP_NAME} ${APP_VERSION} installed to $INSTDIR"
  DetailPrint "${FOOTER}"
SectionEnd

Section "Uninstall"
  SetShellVarContext current

  Call un.CheckInstDir
  ${If} $0 == "bad"
    MessageBox MB_OK|MB_ICONSTOP "Uninstall cannot run from $INSTDIR."
    Abort "Invalid install folder: $INSTDIR"
  ${EndIf}

  DetailPrint "Uninstalling ${APP_NAME} from $INSTDIR"
  DetailPrint "Your settings and lock screen picture will be kept."

  StrCpy $HadOldInstall "0"
  ${If} ${FileExists} "$INSTDIR\${APP_EXE}"
    StrCpy $HadOldInstall "1"
  ${EndIf}

  DetailPrint "Closing ${APP_NAME} if it is running..."
  nsExec::Exec 'taskkill /IM HKLoginScreen.exe /F'
  Pop $0
  Sleep 1000

  DetailPrint "Removing Desktop and Start Menu shortcuts..."
  Delete "$DESKTOP\HK Login Screen.lnk"
  Delete "$SMPROGRAMS\HK Login Screen.lnk"
  Delete "$PROFILE\Desktop\HK Login Screen.lnk"
  Delete "$APPDATA\Microsoft\Windows\Start Menu\Programs\HK Login Screen.lnk"
  ReadEnvStr $0 "OneDrive"
  ${If} $0 != ""
    Delete "$0\Desktop\HK Login Screen.lnk"
  ${EndIf}

  DetailPrint "Removing ${APP_NAME} files..."
  Delete "$INSTDIR\${APP_EXE}"
  Delete "$INSTDIR\HKLoginScreen.ico"
  Delete "$INSTDIR\${APP_ICON}"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\Uninstall.exe"
  ${If} $HadOldInstall == "1"
    RMDir /r "$INSTDIR"
  ${Else}
    RMDir "$INSTDIR"
  ${EndIf}

  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "${APP_KEY}"

  nsExec::Exec 'ie4uinit.exe -show'
  Pop $0

  DetailPrint "${APP_NAME} uninstalled. Settings and lock picture kept."
  DetailPrint "${FOOTER}"
SectionEnd
