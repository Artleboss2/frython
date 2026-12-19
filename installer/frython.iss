; Installateur Windows de Frython — génère Frython-Setup-<version>.exe
; Construit avec Inno Setup 6 (ISCC.exe).

#ifndef AppVersion
  #define AppVersion "2.0.0"
#endif

#define AppName "Frython"
#define AppPublisher "La Communauté Frython"
#define AppURL "https://github.com/Artleboss2/frython"
#define AppExe "frython.exe"

[Setup]
AppId={{8E1C7B2A-3F4D-4E5B-9A6C-1D2E3F4A5B6C}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}/issues
AppUpdatesURL={#AppURL}/releases
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
LicenseFile=..\LICENSE
OutputDir=output
OutputBaseFilename=Frython-Setup-{#AppVersion}
SetupIconFile=..\assets\frython.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName} {#AppVersion}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ChangesAssociations=yes
ChangesEnvironment=yes

[Languages]
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "addtopath"; Description: "Ajouter Frython au PATH (commande « frython » dans le terminal)"; GroupDescription: "Options :"
Name: "associate"; Description: "Associer les fichiers .fy à Frython"; GroupDescription: "Options :"
Name: "desktopicon"; Description: "Créer un raccourci sur le Bureau"; GroupDescription: "Options :"; Flags: unchecked

[Files]
Source: "build\dist\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\frython.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\DOCUMENTATION.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\examples\*.fy"; DestDir: "{app}\examples"; Flags: ignoreversion

[Icons]
Name: "{group}\Lancer Frython (REPL)"; Filename: "{app}\{#AppExe}"; Comment: "Console interactive Frython"
Name: "{group}\Exemples Frython"; Filename: "{app}\examples"
Name: "{group}\Documentation Frython"; Filename: "{app}\DOCUMENTATION.md"
Name: "{group}\Désinstaller Frython"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Frython"; Filename: "{app}\{#AppExe}"; Comment: "Console interactive Frython"; Tasks: desktopicon

[Registry]
; --- Association .fy -> Frython ---
Root: HKA; Subkey: "Software\Classes\.fy"; ValueType: string; ValueName: ""; ValueData: "Frython.SourceFile"; Flags: uninsdeletevalue; Tasks: associate
Root: HKA; Subkey: "Software\Classes\.fy"; ValueType: string; ValueName: "Content Type"; ValueData: "text/x-frython"; Flags: uninsdeletevalue; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Frython.SourceFile"; ValueType: string; ValueName: ""; ValueData: "Programme Frython"; Flags: uninsdeletekey; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Frython.SourceFile\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\frython.ico,0"; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Frython.SourceFile\shell\open"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "Frython"; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Frython.SourceFile\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""; Tasks: associate
Root: HKA; Subkey: "Software\Classes\Applications\{#AppExe}\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""; Flags: uninsdeletekey; Tasks: associate

; --- Ajout au PATH de l'utilisateur ---
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{app}"; Check: NeedsAddPath(ExpandConstant('{app}')); Tasks: addtopath

[Run]
Filename: "{app}\{#AppExe}"; Description: "Lancer la console Frython"; Flags: postinstall nowait skipifsilent

[Code]
function NeedsAddPath(Param: string): Boolean;
var
  OrigPath, Cle: string;
begin
  if not RegQueryStringValue(HKCU, 'Environment', 'Path', OrigPath) then
  begin
    Result := True;
    exit;
  end;
  Cle := Lowercase(Param);
  if (Length(Cle) > 0) and (Cle[Length(Cle)] = '\') then
    Delete(Cle, Length(Cle), 1);
  Result := Pos(';' + Cle + ';', ';' + Lowercase(OrigPath) + ';') = 0;
end;

function RetirerChemin(OrigPath, Chemin: string): string;
var
  Reste, Segment, Cle: string;
  P: Integer;
begin
  Result := '';
  Reste := OrigPath;
  Cle := Lowercase(Chemin);
  while Reste <> '' do
  begin
    P := Pos(';', Reste);
    if P = 0 then
    begin
      Segment := Reste;
      Reste := '';
    end
    else
    begin
      Segment := Copy(Reste, 1, P - 1);
      Reste := Copy(Reste, P + 1, MaxInt);
    end;
    if (Segment <> '') and (Lowercase(Segment) <> Cle) then
    begin
      if Result <> '' then
        Result := Result + ';';
      Result := Result + Segment;
    end;
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  OrigPath: string;
begin
  if CurUninstallStep = usPostUninstall then
  begin
    if RegQueryStringValue(HKCU, 'Environment', 'Path', OrigPath) then
      RegWriteExpandStringValue(HKCU, 'Environment', 'Path', RetirerChemin(OrigPath, ExpandConstant('{app}')));
  end;
end;
