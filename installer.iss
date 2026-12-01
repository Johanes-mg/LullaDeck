[Setup]
AppId={{8D4F3C21-9A14-4B7C-8E22-1F9A0C442B10}
AppName=LullaDeck
AppVersion=3.5.2
AppVerName=LullaDeck 3.5.2
AppPublisher=Johanes-mg
DefaultDirName={autopf}\LullaDeck
DefaultGroupName=LullaDeck
OutputDir=Installeur
OutputBaseFilename=LullaDeckSetup
SetupIconFile=images\logo.ico
Compression=lzma2
SolidCompression=yes
PrivilegesRequired=admin
ArchitecturesInstallIn64BitMode=x64compatible
VersionInfoVersion=3.5.2.0
VersionInfoCompany=Johanes-mg
VersionInfoProductName=LullaDeck
VersionInfoDescription=Utilitaire de maintenance, reparation et diagnostic Windows

[Languages]
Name: "french"; MessagesFile: "compiler:Languages\French.isl"

[Files]
Source: "target\release\lulladeck.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "images\*.png"; DestDir: "{app}\images"; Flags: ignoreversion

[Icons]
Name: "{group}\LullaDeck"; Filename: "{app}\lulladeck.exe"
Name: "{autodesktop}\LullaDeck"; Filename: "{app}\lulladeck.exe"

[Run]
Filename: "{app}\lulladeck.exe"; Description: "Lancer LullaDeck"; Flags: nowait postinstall skipifsilent
