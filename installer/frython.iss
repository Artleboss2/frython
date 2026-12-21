; Installateur Windows de Frython — génère Frython-Setup-<version>.exe
; Construit avec Inno Setup 6.6+ (ISCC.exe). Interface sombre moderne personnalisée.

#ifndef AppVersion
  #define AppVersion "3.4.0"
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
DisableReadyPage=yes
PrivilegesRequired=lowest
LicenseFile=..\LICENSE
OutputDir=output
OutputBaseFilename=Frython-Setup-{#AppVersion}
SetupIconFile=..\assets\frython.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName} {#AppVersion}
Compression=lzma2
SolidCompression=yes
ChangesAssociations=yes
ChangesEnvironment=yes
WizardStyle=modern dark includetitlebar
WizardBackColor=#0e1420
WizardBackImageFile=assets\fond.png
WizardBackImageOpacity=255
WizardImageFile=
WizardSmallImageFile=
WizardSizePercent=110

[Languages]
Name: "french"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "addtopath"; Description: "Ajouter Frython au PATH (commandes « frython » et « fryfri » dans le terminal)"; GroupDescription: "Options :"
Name: "associate"; Description: "Associer les fichiers .fy à Frython"; GroupDescription: "Options :"
Name: "desktopicon"; Description: "Créer un raccourci sur le Bureau"; GroupDescription: "Options :"; Flags: unchecked

[Files]
Source: "build\dist\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "build\dist\fryfri.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\frython.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\documentation.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\llms.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\examples\*.fy"; DestDir: "{app}\examples"; Flags: ignoreversion
Source: "..\bibliotheque\*"; DestDir: "{app}\bibliotheque"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Lancer Frython (REPL)"; Filename: "{app}\{#AppExe}"; Comment: "Console interactive Frython"
Name: "{group}\Exemples Frython"; Filename: "{app}\examples"
Name: "{group}\Documentation Frython"; Filename: "{app}\documentation.md"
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
var
  PageOptions: TWizardPage;
  ChkPath, ChkAssoc, ChkDesktop: TNewCheckBox;
  LblPath, LblAssoc, LblDesktop, LblNote: TNewStaticText;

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

procedure CreerDescription(Page: TWizardPage; Top: Integer; Texte: String; var L: TNewStaticText);
begin
  L := TNewStaticText.Create(Page);
  L.Parent := Page.Surface;
  L.AutoSize := False;
  L.WordWrap := True;
  L.Left := ScaleX(30);
  L.Top := Top;
  L.Width := Page.SurfaceWidth - ScaleX(40);
  L.Height := ScaleY(36);
  L.Caption := Texte;
  L.Font.Name := 'Segoe UI';
  L.Font.Size := 9;
end;

procedure CreerCase(Page: TWizardPage; Top: Integer; Texte: String; var C: TNewCheckBox);
begin
  C := TNewCheckBox.Create(Page);
  C.Parent := Page.Surface;
  C.Left := ScaleX(6);
  C.Top := Top;
  C.Width := Page.SurfaceWidth - ScaleX(12);
  C.Height := ScaleY(26);
  C.Caption := Texte;
  C.Font.Name := 'Segoe UI';
  C.Font.Size := 11;
  C.Font.Style := [fsBold];
  C.Checked := True;
end;

procedure InitializeWizard;
var
  W: Integer;
begin
  { --- Page d'accueil personnalisée --- }
  WizardForm.WelcomeLabel1.Caption := 'Frython {#AppVersion}';
  WizardForm.WelcomeLabel1.Font.Name := 'Segoe UI';
  WizardForm.WelcomeLabel1.Font.Size := 30;
  WizardForm.WelcomeLabel1.Font.Style := [fsBold];
  WizardForm.WelcomeLabel2.AutoSize := False;
  WizardForm.WelcomeLabel2.Height := ScaleY(226);
  WizardForm.WelcomeLabel2.WordWrap := True;
  WizardForm.WelcomeLabel2.Font.Name := 'Segoe UI';
  WizardForm.WelcomeLabel2.Font.Size := 10;
  WizardForm.WelcomeLabel2.Caption :=
    'Le langage de programmation 100 % français, natif et rapide.' + #13#10 +
    'Un seul exécutable écrit en Rust : Python n''est pas nécessaire.' + #13#10#13#10 +
    '• Machine virtuelle rapide et palier entier (fibonacci, boucles)' + #13#10 +
    '• Threads natifs sans GIL : journaux, images, SHA-256 en parallèle' + #13#10 +
    '• Modules natifs : regex, empreintes, fichiers, images, parallélisme' + #13#10 +
    '• Paquets : importez vos modules .fy et dossiers avec __init__.fy' + #13#10 +
    '• fryfri : installez des paquets .fy depuis le dépôt Artleboss2/fryfri' + #13#10 +
    '• frython --install NOM : installez un paquet du dépôt fryfri, sans .fy' + #13#10 +
    '• Aucun droit administrateur requis, installation pour votre compte';

  { --- Page d'options personnalisée --- }
  PageOptions := CreateCustomPage(
    wpSelectTasks,
    'Options d''installation',
    'Choisissez ce que Frython doit configurer sur cet ordinateur.');
  W := PageOptions.SurfaceWidth;

  CreerCase(PageOptions, ScaleY(6), 'Ajouter Frython au PATH (commandes « frython » et « fryfri » dans le terminal)', ChkPath);
  CreerDescription(PageOptions, ScaleY(34),
    'Ajoute le dossier d''installation au PATH de votre compte. Les commandes « frython » et « fryfri » fonctionnent alors dans tous les terminaux.', LblPath);

  CreerCase(PageOptions, ScaleY(84), 'Associer les fichiers .fy à Frython', ChkAssoc);
  CreerDescription(PageOptions, ScaleY(112),
    'Un double-clic sur un programme .fy l''exécute directement avec Frython, avec l''icône du coq.', LblAssoc);

  CreerCase(PageOptions, ScaleY(162), 'Créer un raccourci sur le Bureau', ChkDesktop);
  ChkDesktop.Checked := False;
  CreerDescription(PageOptions, ScaleY(190),
    'Ajoute une icône Frython sur le Bureau pour lancer la console interactive.', LblDesktop);

  LblNote := TNewStaticText.Create(PageOptions);
  LblNote.Parent := PageOptions.Surface;
  LblNote.AutoSize := False;
  LblNote.WordWrap := True;
  LblNote.Left := ScaleX(6);
  LblNote.Top := ScaleY(248);
  LblNote.Width := W - ScaleX(12);
  LblNote.Height := ScaleY(44);
  LblNote.Caption := 'Les exemples, la documentation, le paquet d''exemple « statistiques » et la licence MIT sont toujours inclus.';
  LblNote.Font.Name := 'Segoe UI';
  LblNote.Font.Size := 9;
end;

function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := (PageID = wpSelectTasks);
end;

function NextButtonClick(CurPageID: Integer): Boolean;
var
  Taches: String;
begin
  Result := True;
  if CurPageID = PageOptions.ID then
  begin
    Taches := '';
    if ChkPath.Checked then
      Taches := Taches + 'addtopath,'
    else
      Taches := Taches + '!addtopath,';
    if ChkAssoc.Checked then
      Taches := Taches + 'associate,'
    else
      Taches := Taches + '!associate,';
    if ChkDesktop.Checked then
      Taches := Taches + 'desktopicon'
    else
      Taches := Taches + '!desktopicon';
    WizardSelectTasks(Taches);
  end;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if CurPageID = wpWelcome then
  begin
    WizardForm.NextButton.Caption := 'Continuer >';
  end
  else if CurPageID = wpLicense then
  begin
    WizardForm.NextButton.Caption := 'Accepter';
    WizardForm.PageNameLabel.Caption := 'Licence MIT';
    WizardForm.PageDescriptionLabel.Caption := 'Lisez et acceptez la licence pour installer Frython.';
  end
  else if CurPageID = wpSelectDir then
  begin
    WizardForm.NextButton.Caption := 'Continuer >';
    WizardForm.PageNameLabel.Caption := 'Dossier d''installation';
    WizardForm.PageDescriptionLabel.Caption := 'Choisissez où installer Frython. Aucun droit administrateur n''est requis.';
  end
  else if CurPageID = PageOptions.ID then
  begin
    WizardForm.NextButton.Caption := 'Installer';
  end
  else if CurPageID = wpInstalling then
  begin
    WizardForm.PageNameLabel.Caption := 'Installation en cours';
    WizardForm.PageDescriptionLabel.Caption := 'Frython copie ses fichiers sur votre ordinateur...';
  end
  else if CurPageID = wpFinished then
  begin
    WizardForm.NextButton.Caption := 'Terminer';
    WizardForm.FinishedHeadingLabel.Caption := 'Frython est prêt !';
    WizardForm.FinishedLabel.Caption :=
      'Frython {#AppVersion} a été installé avec succès.' + #13#10#13#10 +
      'Tapez « frython --version » ou « fryfri --version » dans un nouveau terminal pour vérifier.' + #13#10 +
      'Documentation, exemples et paquet « statistiques » sont dans le dossier d''installation.';
  end;
end;
