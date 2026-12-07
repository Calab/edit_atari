; Inno Setup script for the Windows installer. The workflow runs:
;   iscc /DAppVersion=1.8.2 /DStageDir=<folder> /DAppURL=<url> edit-atari.iss
; StageDir holds edit-atari.exe, the documents and the fonts and samples
; folders (the same layout as the .zip package).

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef StageDir
  #define StageDir "."
#endif
#ifndef AppURL
  #define AppURL ""
#endif

[Setup]
; Never change this: it is how a later version finds and replaces this one.
AppId={{6F0B8E1A-3C57-4E0D-9B52-A7D2C14E8F36}
AppName=Edit Atari
AppVersion={#AppVersion}
AppVerName=Edit Atari {#AppVersion}
AppPublisher=Steve Norton
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}
AppUpdatesURL={#AppURL}/releases
DefaultDirName={autopf}\Edit Atari
DefaultGroupName=Edit Atari
UninstallDisplayIcon={app}\edit-atari.exe
SetupIconFile={#StageDir}\edit-atari.ico
LicenseFile={#StageDir}\LICENSE
OutputDir=.
OutputBaseFilename=edit-atari-{#AppVersion}-windows-x86_64-setup
Compression=lzma2
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
; Everyone's Program Files by default; the first page offers "only for me".
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog
WizardStyle=modern
DisableProgramGroupPage=yes

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; Flags: unchecked

[Files]
Source: "{#StageDir}\edit-atari.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\edit-atari.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\THIRD_PARTY.txt"; DestDir: "{app}"; Flags: ignoreversion
; Atari fonts for View > Fonts (the program looks in fonts\FNT beside itself),
; and the EightBit Atari font to install by hand.
Source: "{#StageDir}\fonts\*"; DestDir: "{app}\fonts"; Flags: ignoreversion recursesubdirs
; Example files for the user to open.
Source: "{#StageDir}\samples\*"; DestDir: "{app}\samples"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{autoprograms}\Edit Atari"; Filename: "{app}\edit-atari.exe"
Name: "{autoprograms}\Edit Atari Samples"; Filename: "{app}\samples"
Name: "{autodesktop}\Edit Atari"; Filename: "{app}\edit-atari.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\edit-atari.exe"; Description: "Start Edit Atari"; Flags: nowait postinstall skipifsilent
