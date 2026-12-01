; Inno Setup script for the Windows installer. The workflow runs:
;   iscc /DAppVersion=1.5.0 /DStageDir=<folder> /DAppURL=<url> atari_editor.iss
; StageDir holds atari_editor.exe, the documents and the fonts folder
; (the same layout as the .zip package).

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
UninstallDisplayIcon={app}\atari_editor.exe
SetupIconFile={#StageDir}\atari_editor.ico
LicenseFile={#StageDir}\LICENSE
OutputDir=.
OutputBaseFilename=atari_editor-{#AppVersion}-windows-x86_64-setup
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
Source: "{#StageDir}\atari_editor.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\atari_editor.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\THIRD_PARTY.txt"; DestDir: "{app}"; Flags: ignoreversion
; Atari fonts for View > Fonts (the program looks in fonts\FNT beside itself),
; and the EightBit Atari font to install by hand.
Source: "{#StageDir}\fonts\*"; DestDir: "{app}\fonts"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{autoprograms}\Edit Atari"; Filename: "{app}\atari_editor.exe"
Name: "{autodesktop}\Edit Atari"; Filename: "{app}\atari_editor.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\atari_editor.exe"; Description: "Start Edit Atari"; Flags: nowait postinstall skipifsilent
