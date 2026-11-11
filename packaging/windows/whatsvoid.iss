; No longer shipped: releases after 0.20.1 ship only the Windows Installer
; package (whatsvoid.wxs), which takes over a copy this script installed.
; test-installer.ps1 still builds it to make such a copy to take over.
;
; Windows installer built from a release binary with Inno Setup 6.3 or newer:
;
;   iscc /DVersion=0.1.0 /DArch=x86_64 /DBinary=...\whatsvoid.exe ^
;        /DOutputDir=dist packaging\windows\whatsvoid.iss
;
; Arch matches the Rust target: x86_64 or aarch64. Installation uses the
; current user's Programs folder and does not need administrator rights.
; Updates close a running copy before replacing it.

#ifndef Version
  #error Version must be defined on the ISCC command line
#endif
#ifndef Arch
  #error Arch must be defined on the ISCC command line (x86_64 or aarch64)
#endif
#ifndef NumericVersion
  #define NumericVersion Version
#endif
#ifndef Binary
  #error Binary must be defined on the ISCC command line
#endif
#ifndef OutputDir
  #error OutputDir must be defined on the ISCC command line
#endif
#if Arch == "aarch64"
  #define InnoArch "arm64"
#else
  #define InnoArch "x64compatible"
#endif

#define AppName "WhatsVoid"
#define AppExeName "whatsvoid.exe"

[Setup]
; Never change: this is how Windows tells an update from a new program.
AppId={{F2512314-384A-4002-9933-AB840FD01639}
AppName={#AppName}
AppVersion={#Version}
AppVerName={#AppName} {#Version}
AppPublisher=Carmine Paolino
AppCopyright=© 2026 Carmine Paolino
AppPublisherURL=https://zapfast.rocks
AppSupportURL=https://github.com/crmne/zapfast/issues
AppUpdatesURL=https://github.com/crmne/zapfast/releases
DefaultDirName={localappdata}\Programs\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed={#InnoArch}
ArchitecturesInstallIn64BitMode={#InnoArch}
MinVersion=10.0
LicenseFile=..\..\LICENSE
OutputDir={#OutputDir}
OutputBaseFilename=whatsvoid-v{#Version}-{#Arch}-pc-windows-msvc-setup
SetupIconFile=whatsvoid.ico
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
UninstallDisplayIcon={app}\{#AppExeName}
VersionInfoVersion={#NumericVersion}.0

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"; Flags: unchecked

[Files]
Source: "{#Binary}"; DestDir: "{app}"; Flags: ignoreversion
; Updaters up to 0.16.5 relaunch the executable they were started from, so an
; update begun as whatsvoid.exe needs that file to come back (as Spotifast's
; #582). The app deletes the copy once it starts as whatsvoid.exe with no update
; running, and later updaters relaunch whatsvoid.exe themselves.
Source: "{#Binary}"; DestDir: "{app}"; DestName: "whatsvoid.exe"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\THIRD-PARTY-NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion

Source: "whatsvoid-installer.txt"; DestDir: "{app}"; Flags: ignoreversion

[InstallDelete]
; AppId keeps upgrades in the existing installation directory. Remove the
; previous shortcuts; whatsvoid.exe is kept above for older updaters.
Type: files; Name: "{autoprograms}\WhatsVoid.lnk"
Type: files; Name: "{autodesktop}\WhatsVoid.lnk"

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExeName}"; AppUserModelID: "me.paolino.whatsvoid"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon; AppUserModelID: "me.paolino.whatsvoid"

[Run]
Filename: "{app}\{#AppExeName}"; Description: "Launch {#AppName}"; Flags: nowait postinstall skipifsilent
