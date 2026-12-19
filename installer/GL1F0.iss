#define Product "GL1F0 Studio"
#define Player "GL1F0-Studio.exe"
#ifndef Version
  #error Use scripts/release.py to supply Version, SourceDir and Art
#endif

[Setup]
AppId=GL1F0.Studio
AppName={#Product}
AppVersion={#Version}
AppPublisher=Lucas Reis - lucaseodr
AppPublisherURL=https://github.com/lucaseodr/GL1F0
AppSupportURL=https://github.com/lucaseodr/GL1F0/issues
AppUpdatesURL=https://github.com/lucaseodr/GL1F0/releases
AppCopyright=Copyright (C) 2026 Lucas Reis - lucaseodr
VersionInfoVersion={#Version}.0
VersionInfoProductName={#Product}
VersionInfoProductVersion={#Version}.0
VersionInfoProductTextVersion={#Version}
VersionInfoOriginalFileName=GL1F0-{#Version}-setup-x64.exe
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DefaultDirName={localappdata}\Programs\GL1F0
DefaultGroupName=GL1F0
DisableDirPage=no
DisableProgramGroupPage=yes
DisableWelcomePage=no
UsePreviousTasks=no
UninstallDisplayIcon={app}\{#Player}
OutputBaseFilename=GL1F0-{#Version}-setup-x64
SetupIconFile={#Art}\studio.ico
WizardStyle=modern dark includetitlebar
WizardImageFile={#Art}\sidebar.png
WizardSmallImageFile={#Art}\logo.png
WizardImageStretch=yes
WizardSizePercent=115
Compression=lzma2
SolidCompression=yes
CloseApplications=no
RestartApplications=no
#ifdef IsolatedTest
CreateUninstallRegKey=no
UsePreviousAppDir=no
UsePreviousLanguage=no
#endif

[Languages]
Name: "pt"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"

[Messages]
pt.WelcomeLabel1=GL1F0 Studio
pt.WelcomeLabel2=Wallpapers animados em ASCII para Windows.%n%nEscolha entre 17 cenas, crie uma composição ou estenda um panorama pelos seus monitores.%n%nVocê vai escolher onde instalar o programa e onde guardar seus arquivos.%n%nVersão {#Version}   /   Windows x64
pt.WizardSelectDir=Pasta do aplicativo
pt.SelectDirDesc=Onde você quer instalar o GL1F0 Studio?
pt.SelectDirLabel3=O programa, o conversor e o servidor MCP ficarão nesta pasta.
pt.SelectDirBrowseLabel=Escolha uma pasta com permissão de escrita. Na próxima etapa você escolherá onde salvar seus dados.
pt.ButtonNext=Avançar
pt.ButtonBack=Voltar
pt.FinishedHeadingLabel=GL1F0 Studio instalado
pt.FinishedLabel=Abra a Biblioteca, escolha uma cena e confira a prévia antes de aplicar.
en.WelcomeLabel1=GL1F0 Studio
en.WelcomeLabel2=Animated ASCII wallpapers for Windows.%n%nPick from 17 scenes, compose your own or span a panorama across your displays.%n%nChoose separate locations for the application and your personal files.%n%nVersion {#Version}   /   Windows x64
en.WizardSelectDir=Application folder
en.SelectDirDesc=Where would you like to install GL1F0 Studio?
en.SelectDirLabel3=The player, converter and MCP server will be installed here.
en.SelectDirBrowseLabel=Choose a writable folder. You will select the location for your personal data next.

es.WelcomeLabel1=GL1F0 Studio
es.WelcomeLabel2=Fondos animados en ASCII para Windows.%n%nElige entre 17 escenas, crea una composición o extiende un panorama por tus pantallas.%n%nPodrás elegir dónde instalar la aplicación y dónde guardar tus archivos.%n%nVersión {#Version}   /   Windows x64
es.WizardSelectDir=Carpeta de la aplicación
es.SelectDirDesc=¿Dónde quieres instalar GL1F0 Studio?
es.SelectDirLabel3=Esta carpeta contendrá el reproductor, el conversor y el servidor MCP.
es.SelectDirBrowseLabel=Elige una carpeta con permiso de escritura. En el siguiente paso elegirás dónde guardar tus datos.
es.FinishedHeadingLabel=GL1F0 Studio instalado
es.FinishedLabel=Abre la Biblioteca, elige una escena y comprueba la vista previa antes de aplicarla.

[CustomMessages]
es.DataTitle=Carpeta de datos
es.DataDesc=¿Dónde quieres guardar tus creaciones?
es.DataText=Aquí se guardarán tus fondos, proyectos, ajustes, listas y preferencias. La carpeta se conservará al desinstalar GL1F0.
es.DataPath=Ubicación de los datos
es.DataNote=Puedes usar otro disco. Si cambias la carpeta al actualizar, los archivos anteriores quedarán en su ubicación original.
es.Import=Copiar proyectos y fondos de una versión portátil
es.Pick=Elige la carpeta de la versión portátil que contiene Wallpapers.
es.Invalid=Elige una carpeta con permiso de escritura fuera de la carpeta de la aplicación. Evita la raíz del disco.
es.Running=Cierra GL1F0 desde la bandeja del sistema y cierra el cliente MCP antes de continuar.
es.Launch=Abrir GL1F0 Studio
es.Startup=Iniciar GL1F0 con Windows
pt.DataTitle=Pasta de dados
en.DataTitle=Data folder
pt.DataDesc=Onde você quer guardar suas criações?
en.DataDesc=Where would you like to store your work?
pt.DataText=Seus wallpapers, projetos, presets, playlists e preferências ficarão aqui. Esta pasta será mantida ao desinstalar o GL1F0.
en.DataText=Your wallpapers, projects, presets, playlists and preferences live here. This folder is kept when you uninstall GL1F0.
pt.DataPath=Local dos dados
en.DataPath=Data location
pt.DataNote=Você pode usar outro disco. Se mudar de pasta em uma atualização, os arquivos anteriores continuarão no local original.
en.DataNote=You can use another drive. If you change this folder during an update, existing files stay in the original location.
pt.Import=Copiar projetos e wallpapers de uma versão portátil
en.Import=Copy projects and wallpapers from a portable edition
pt.Pick=Selecione a pasta da versão portátil que contém Wallpapers.
en.Pick=Choose the portable folder containing Wallpapers.
pt.Invalid=Escolha uma pasta gravável separada, fora da pasta do aplicativo. Evite a raiz do disco.
en.Invalid=Choose a separate writable folder outside the application directory. Avoid the drive root.
pt.Running=Encerre o GL1F0 pelo ícone na bandeja e feche o cliente MCP antes de continuar.
en.Running=Exit GL1F0 from the system tray and close your MCP client before continuing.
pt.Launch=Abrir GL1F0 Studio
en.Launch=Launch GL1F0 Studio
pt.Startup=Iniciar o GL1F0 com o Windows
en.Startup=Start GL1F0 with Windows

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked
Name: "login"; Description: "{cm:Startup}"; Flags: unchecked

[Files]
Source: "{#SourceDir}\*"; DestDir: "{app}"; Excludes: "Wallpapers\*,Presets\*,LEIA-ME.txt"; Flags: ignoreversion recursesubdirs
Source: "{code:PortableDir}\Wallpapers\*.glifo"; DestDir: "{code:DataDir}\Wallpapers"; Flags: external onlyifdoesntexist uninsneveruninstall skipifsourcedoesntexist; Check: ImportSelected
Source: "{code:PortableDir}\Wallpapers\*.glifo-project"; DestDir: "{code:DataDir}\Wallpapers"; Flags: external onlyifdoesntexist uninsneveruninstall skipifsourcedoesntexist; Check: ImportSelected
Source: "{code:PortableDir}\Presets\*.json"; DestDir: "{code:DataDir}\Presets"; Flags: external onlyifdoesntexist uninsneveruninstall skipifsourcedoesntexist; Check: ImportSelected
Source: "{#SourceDir}\Wallpapers\*.glifo-project"; DestDir: "{code:DataDir}\Wallpapers"; Flags: onlyifdoesntexist uninsneveruninstall
Source: "{#SourceDir}\Presets\*.json"; DestDir: "{code:DataDir}\Presets"; Flags: onlyifdoesntexist uninsneveruninstall

[UninstallDelete]
Type: files; Name: "{app}\GL1F0.installed"

#ifndef IsolatedTest
[Icons]
Name: "{group}\{#Product}"; Filename: "{app}\{#Player}"
Name: "{group}\{cm:DataTitle}"; Filename: "{code:DataDir}"
Name: "{userdesktop}\{#Product}"; Filename: "{app}\{#Player}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "GL1F0Studio"; ValueData: """{app}\{#Player}"" --login"; Tasks: login

[Run]
Filename: "{app}\{#Player}"; Description: "{cm:Launch}"; Flags: postinstall nowait skipifsilent
#endif

[Code]
var
  DataPage: TInputDirWizardPage;
  ImportBox: TNewCheckBox;
  Portable: String;

function DataDir(Param: String): String;
begin
  Result := RemoveBackslashUnlessRoot(ExpandFileName(Trim(DataPage.Values[0])));
end;

function PortableDir(Param: String): String;
begin
  Result := Portable;
end;

function ImportSelected: Boolean;
begin
  Result := Portable <> '';
end;

procedure InitializeWizard;
var Note: TNewStaticText;
begin
  DataPage := CreateInputDirPage(wpSelectDir, CustomMessage('DataTitle'), CustomMessage('DataDesc'),
    CustomMessage('DataText'), False, 'GL1F0');
  DataPage.Add(CustomMessage('DataPath'));
  DataPage.Values[0] := ExpandConstant('{param:DATADIR}');
  if DataPage.Values[0] = '' then
    DataPage.Values[0] := GetPreviousData('DataDir', ExpandConstant('{localappdata}\Glifo'));
  Note := TNewStaticText.Create(DataPage);
  Note.Parent := DataPage.Surface;
  Note.Top := DataPage.Edits[0].Top + DataPage.Edits[0].Height + ScaleY(16);
  Note.AutoSize := False;
  Note.WordWrap := True;
  Note.Width := DataPage.SurfaceWidth;
  Note.Height := ScaleY(44);
  Note.Caption := CustomMessage('DataNote');
  ImportBox := TNewCheckBox.Create(DataPage);
  ImportBox.Parent := DataPage.Surface;
  ImportBox.Top := Note.Top + Note.Height + ScaleY(10);
  ImportBox.Width := DataPage.SurfaceWidth;
  ImportBox.Caption := CustomMessage('Import');
  WizardForm.WelcomeLabel1.Font.Color := $005589FF;
  WizardForm.PageNameLabel.Font.Color := $005589FF;
end;

procedure RegisterPreviousData(PreviousDataKey: Integer);
begin
  SetPreviousData(PreviousDataKey, 'DataDir', DataDir(''));
end;

function ValidDataDir: Boolean;
var A, D: String;
begin
  A := Lowercase(AddBackslash(ExpandFileName(WizardDirValue)));
  D := Lowercase(AddBackslash(DataDir('')));
  Result := (Length(D) > 3) and (Pos(A,D) <> 1) and (Pos(D,A) <> 1) and
    (Trim(DataPage.Values[0]) <> '') and (ExtractFileDrive(DataPage.Values[0]) <> '');
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if CurPageID <> DataPage.ID then exit;
  Result := ValidDataDir;
  if not Result then begin
    MsgBox(CustomMessage('Invalid'), mbError, MB_OK);
    exit;
  end;
  Portable := '';
  if ImportBox.Checked then begin
    Result := BrowseForFolder(CustomMessage('Pick'), Portable, False);
    if Result and not DirExists(AddBackslash(Portable) + 'Wallpapers') then begin
      MsgBox(CustomMessage('Pick'), mbError, MB_OK);
      Result := False;
    end;
  end;
end;

function UpdateReadyMemo(Space, NewLine, UserInfo, DirInfo, TypeInfo, Components, GroupInfo, Tasks: String): String;
begin
  Result := DirInfo + NewLine + NewLine + CustomMessage('DataTitle') + NewLine + Space + DataDir('');
  if Portable <> '' then Result := Result + NewLine + CustomMessage('Import') + NewLine + Space + Portable;
  if Tasks <> '' then Result := Result + NewLine + NewLine + Tasks;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  if not ValidDataDir then Result := CustomMessage('Invalid');
#ifndef IsolatedTest
  if FindWindowByClassName('Glifo.Studio.Lab.Editor') <> 0 then Result := CustomMessage('Running');
#else
  Portable := ExpandConstant('{param:TESTPORTABLE}');
#endif
end;

procedure CurStepChanged(CurStep: TSetupStep);
var Lines: TArrayOfString;
begin
  if CurStep = ssPostInstall then begin
    SetArrayLength(Lines, 1);
    Lines[0] := DataDir('');
    if not SaveStringsToUTF8File(ExpandConstant('{app}\GL1F0.installed'), Lines, False) then
      RaiseException(CustomMessage('Invalid'));
  end;
end;

#ifndef IsolatedTest
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var Cmd: String;
begin
  if (CurUninstallStep = usUninstall) and
     RegQueryStringValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'GL1F0Studio', Cmd)
     and (CompareText(Cmd, ExpandConstant('"{app}\{#Player}" --login')) = 0) then
    RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'GL1F0Studio');
end;
#endif
