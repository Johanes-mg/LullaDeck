#define AppName "LullaDeck"
#define AppVersion "3.5.2"
#define AppPublisher "Johanes-mg"
#define AppExe "lulladeck.exe"

[Setup]
AppId={{9B4D7E21-5C8A-4F3B-9E12-LULLADECK352}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
OutputDir=D:\Creation\Rust\LullaDeck\Installeur
OutputBaseFilename=LullaDeckSetup
SetupIconFile=D:\Creation\Rust\LullaDeck\images\logo.ico
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=admin
UninstallDisplayIcon={app}\{#AppExe}
VersionInfoVersion={#AppVersion}
VersionInfoCompany={#AppPublisher}
VersionInfoDescription={#AppName} - Utilitaire de maintenance, reparation et diagnostic Windows
VersionInfoProductName={#AppName}
VersionInfoProductVersion={#AppVersion}
VersionInfoCopyright={#AppPublisher}

[Languages]
Name: "french"; MessagesFile: "compiler:Languages\French.isl"

[Files]
Source: "D:\ForWindows\Dependances\RustCache\target\x86_64-pc-windows-gnullvm\release\lulladeck.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "D:\Creation\Rust\LullaDeck\images\*.png"; DestDir: "{app}\images"; Flags: ignoreversion
Source: "D:\Creation\Rust\LullaDeck\images\logo.ico"; DestDir: "{app}\images"; Flags: ignoreversion

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{group}\Desinstaller {#AppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Creer un raccourci sur le Bureau"; GroupDescription: "Raccourcis:"

[Run]
Filename: "{app}\{#AppExe}"; Description: "Lancer {#AppName}"; Flags: nowait postinstall skipifsilent
