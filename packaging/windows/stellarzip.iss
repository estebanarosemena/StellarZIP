; StellarZIP's Windows installer (Inno Setup 6). Built by packaging/windows/build.ps1.
; Installs for the current user without asking for administrator rights; "for all users" asks for them.
; This file is generated once from a script and kept by hand since: edit it directly.

#ifndef SZ_VERSION
  #define SZ_VERSION "0.1.0"
#endif

[Setup]
AppId={{6B1F5A3E-2C84-4D7B-9E51-3A0D8C7F4B29}
AppName=StellarZIP
AppVersion={#SZ_VERSION}
AppVerName=StellarZIP {#SZ_VERSION}
AppPublisher=Esteban Arosemena
AppPublisherURL=https://github.com/estebanarosemena/StellarZIP
AppSupportURL=https://github.com/estebanarosemena/StellarZIP/issues
AppUpdatesURL=https://github.com/estebanarosemena/StellarZIP/releases
VersionInfoVersion={#SZ_VERSION}
DefaultDirName={autopf}\StellarZIP
DefaultGroupName=StellarZIP
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile=..\..\LICENSE
SetupIconFile=..\..\assets\icon\stellarzip.ico
UninstallDisplayIcon={app}\stellarzip.exe
UninstallDisplayName=StellarZIP
OutputDir=..\..\dist
OutputBaseFilename=StellarZIP-{#SZ_VERSION}-windows-x64-setup
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ChangesAssociations=yes
CloseApplications=yes
RestartApplications=no
SetupLogging=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
Name: "italian"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "japanese"; MessagesFile: "compiler:Languages\Japanese.isl"

[CustomMessages]
english.TaskAssoc=Offer StellarZIP under "Open with" for archives (ZIP, RAR, 7Z, TAR, ISO and more)
english.TaskMenu=Add StellarZIP to the right-click menu (Add, Compress, Extract)
english.RunApp=Open StellarZIP
spanish.TaskAssoc=Ofrecer StellarZIP en "Abrir con" para archivos comprimidos (ZIP, RAR, 7Z, TAR, ISO y más)
spanish.TaskMenu=Añadir StellarZIP al menú contextual (Añadir, Comprimir, Extraer)
spanish.RunApp=Abrir StellarZIP

[Tasks]
Name: "assoc"; Description: "{cm:TaskAssoc}"; GroupDescription: "Windows"
Name: "ctxmenu"; Description: "{cm:TaskMenu}"; GroupDescription: "Windows"
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\..\target\release\stellarzip.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\PRIVACY.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\StellarZIP"; Filename: "{app}\stellarzip.exe"
Name: "{autodesktop}\StellarZIP"; Filename: "{app}\stellarzip.exe"; Tasks: desktopicon

[Registry]
Root: HKA; Subkey: "Software\Classes\StellarZIP.Archive"; ValueType: string; ValueName: ""; ValueData: "Archive"; Flags: uninsdeletekey; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\StellarZIP.Archive\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\stellarzip.exe,0"; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\StellarZIP.Archive\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\stellarzip.exe"" ""%1"""; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\Applications\stellarzip.exe"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "StellarZIP"; Flags: uninsdeletekey; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\Applications\stellarzip.exe\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\stellarzip.exe"" ""%1"""; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.zip\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.7z\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.rar\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.tar\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.gz\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.tgz\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.xz\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.txz\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.bz2\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.tbz2\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.zst\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.tzst\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.cab\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.iso\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.lzh\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.lha\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.arj\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.ace\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.z\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.dmg\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\.wim\OpenWithProgids"; ValueType: string; ValueName: "StellarZIP.Archive"; ValueData: ""; Flags: uninsdeletevalue; Tasks: assoc
Root: HKA; Subkey: "Software\Classes\StellarZIP.AddMenu\shell\1add"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Add to archive..."; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\StellarZIP.AddMenu\shell\1add\command"; ValueType: string; ValueName: ""; ValueData: """{app}\stellarzip.exe"" --add --collect ""%1"""; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\StellarZIP.AddMenu\shell\2zip"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Compress to ZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\StellarZIP.AddMenu\shell\2zip\command"; ValueType: string; ValueName: ""; ValueData: """{app}\stellarzip.exe"" --quick ZIP --collect ""%1"""; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\StellarZIP.AddMenu\shell\3sevenz"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Compress to 7Z"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\StellarZIP.AddMenu\shell\3sevenz\command"; ValueType: string; ValueName: ""; ValueData: """{app}\stellarzip.exe"" --quick 7Z --collect ""%1"""; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\StellarZIP.ExtractMenu\shell\1open"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Open with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\StellarZIP.ExtractMenu\shell\1open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\stellarzip.exe"" ""%1"""; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\StellarZIP.ExtractMenu\shell\2here"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract here"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\StellarZIP.ExtractMenu\shell\2here\command"; ValueType: string; ValueName: ""; ValueData: """{app}\stellarzip.exe"" --extract-here ""%1"""; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\StellarZIP.ExtractMenu\shell\3folder"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract to a folder"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\StellarZIP.ExtractMenu\shell\3folder\command"; ValueType: string; ValueName: ""; ValueData: """{app}\stellarzip.exe"" --extract-folder ""%1"""; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\*\shell\StellarZIP.Add"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Add with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\*\shell\StellarZIP.Add"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\*\shell\StellarZIP.Add"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.AddMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\Directory\shell\StellarZIP.Add"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Add with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\Directory\shell\StellarZIP.Add"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\Directory\shell\StellarZIP.Add"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.AddMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.zip\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.zip\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.zip\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.7z\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.7z\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.7z\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.rar\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.rar\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.rar\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tar\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tar\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tar\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.gz\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.gz\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.gz\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tgz\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tgz\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tgz\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xz\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xz\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.xz\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.txz\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.txz\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.txz\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.bz2\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.bz2\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.bz2\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tbz2\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tbz2\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tbz2\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.zst\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.zst\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.zst\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tzst\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tzst\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.tzst\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.cab\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.cab\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.cab\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.iso\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.iso\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.iso\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.lzh\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.lzh\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.lzh\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.lha\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.lha\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.lha\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.arj\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.arj\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.arj\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ace\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ace\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.ace\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.z\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.z\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.z\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.dmg\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.dmg\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.dmg\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wim\shell\StellarZIP.Extract"; ValueType: string; ValueName: "MUIVerb"; ValueData: "Extract with StellarZIP"; Flags: uninsdeletekey; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wim\shell\StellarZIP.Extract"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\stellarzip.exe"; Tasks: ctxmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.wim\shell\StellarZIP.Extract"; ValueType: string; ValueName: "ExtendedSubCommandsKey"; ValueData: "StellarZIP.ExtractMenu"; Tasks: ctxmenu

[Run]
Filename: "{app}\stellarzip.exe"; Description: "{cm:RunApp}"; Flags: nowait postinstall skipifsilent
