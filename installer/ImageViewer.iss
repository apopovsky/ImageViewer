#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

#ifndef ExePath
  #define ExePath "..\target\release\ImageViewer.exe"
#endif

#ifndef OutputDir
  #define OutputDir "..\dist"
#endif

[Setup]
AppId={{7E8B6F52-3C14-4A9E-9F6A-2D8F5E3A1C90}
AppName=ImageViewer
AppVersion={#AppVersion}
AppVerName=ImageViewer {#AppVersion}
AppPublisher=apopovsky
AppPublisherURL=https://github.com/apopovsky/ImageViewer
AppSupportURL=https://github.com/apopovsky/ImageViewer/issues
AppUpdatesURL=https://github.com/apopovsky/ImageViewer/releases
DefaultDirName={localappdata}\Programs\ImageViewer
DefaultGroupName=ImageViewer
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableWelcomePage=yes
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
ShowLanguageDialog=no
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
CloseApplications=yes
UninstallDisplayName=ImageViewer
UninstallDisplayIcon={app}\ImageViewer.exe
OutputDir={#OutputDir}
OutputBaseFilename=ImageViewer-Setup-{#AppVersion}
#ifdef AppIcon
SetupIconFile={#AppIcon}
#endif

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "portuguese"; MessagesFile: "compiler:Languages\Portuguese.isl"
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
Name: "german"; MessagesFile: "compiler:Languages\German.isl"
Name: "italian"; MessagesFile: "compiler:Languages\Italian.isl"

[CustomMessages]
english.LaunchAndAssociate=Launch ImageViewer and configure file associations
spanish.LaunchAndAssociate=Abrir ImageViewer y configurar asociaciones de archivos
portuguese.LaunchAndAssociate=Abrir o ImageViewer e configurar associações de ficheiros
brazilianportuguese.LaunchAndAssociate=Abrir o ImageViewer e configurar associações de arquivos
french.LaunchAndAssociate=Lancer ImageViewer et configurer les associations de fichiers
german.LaunchAndAssociate=ImageViewer starten und Dateizuordnungen konfigurieren
italian.LaunchAndAssociate=Avvia ImageViewer e configura le associazioni dei file

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#ExePath}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\ImageViewer"; Filename: "{app}\ImageViewer.exe"
Name: "{autodesktop}\ImageViewer"; Filename: "{app}\ImageViewer.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\ImageViewer.exe"; Parameters: "--associate"; Description: "{cm:LaunchAndAssociate}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{app}\ImageViewer.exe"; Parameters: "--uninstall-quiet"; RunOnceId: "CleanImageViewerRegistry"; Flags: runhidden
