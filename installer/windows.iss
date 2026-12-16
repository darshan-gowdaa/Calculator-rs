#ifndef AppVersion
  #error AppVersion must be supplied by package.ps1
#endif

[Setup]
AppId=calculator-rs.Desktop
AppName=calculator-rs
AppVersion={#AppVersion}
AppPublisher=Darshan Gowda G S
AppPublisherURL=https://github.com/darshan-gowdaa
DefaultDirName={localappdata}\Programs\calculator-rs
DefaultGroupName=calculator-rs
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
MinVersion=10.0
#if TargetArch == "aarch64"
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#else
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#endif
SetupIconFile=..\assets\calculator-rs.ico
UninstallDisplayIcon={app}\bin\calculator-rs.exe
OutputBaseFilename=calculator-rs-v{#AppVersion}-windows-{#TargetArch}-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern dynamic
VersionInfoVersion={#AppVersion}
CloseApplications=yes
RestartApplications=no
ChangesEnvironment=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
english.AddToPath=Add calculator-rs to my PATH
english.StartMenu=Create a Start menu shortcut
english.Launch=Open calculator-rs
english.CalculatorKey=Use calculator-rs for the calculator key
english.DirectoryConflict=Choose an empty folder or the folder of an existing calculator-rs installation.
english.DirectoryChanged=Use the registered calculator-rs folder, or uninstall it before choosing a different folder.

[Tasks]
Name: "startmenu"; Description: "{cm:StartMenu}"
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked
Name: "userpath"; Description: "{cm:AddToPath}"; Flags: unchecked
Name: "calculatorkey"; Description: "{cm:CalculatorKey}"; Flags: unchecked

[Files]
Source: "{#AppBinary}"; DestDir: "{app}\bin"; DestName: "calculator-rs.exe"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "calculator-rs-LICENSE.txt"; Flags: ignoreversion
Source: "..\licenses\gpui-kit-material-color\*"; DestDir: "{app}\licenses\gpui-kit-material-color"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\licenses\space-grotesk\*"; DestDir: "{app}\licenses\space-grotesk"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\assets\calculator-rs.ico"; DestDir: "{userappdata}\calculator-rs\data"; DestName: "theme.ico"; Flags: onlyifdoesntexist uninsneveruninstall

[Icons]
Name: "{userprograms}\calculator-rs"; Filename: "{app}\bin\calculator-rs.exe"; IconFilename: "{userappdata}\calculator-rs\data\theme.ico"; WorkingDir: "{app}"; AppUserModelID: "DarshanGowdaGS.calculator-rs.Desktop"; Tasks: startmenu
Name: "{userdesktop}\calculator-rs"; Filename: "{app}\bin\calculator-rs.exe"; IconFilename: "{userappdata}\calculator-rs\data\theme.ico"; WorkingDir: "{app}"; AppUserModelID: "DarshanGowdaGS.calculator-rs.Desktop"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\calculator-rs.exe"; ValueType: string; ValueName: ""; ValueData: "{app}\bin\calculator-rs.exe"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\calculator-rs.exe"; ValueType: string; ValueName: "Path"; ValueData: "{app}\bin"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Microsoft\DirectX\UserGpuPreferences"; ValueType: string; ValueName: "{app}\bin\calculator-rs.exe"; ValueData: "GpuPreference=1;"; Flags: uninsdeletevalue

[Run]
Filename: "{app}\bin\calculator-rs.exe"; Description: "{cm:Launch}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: files; Name: "{app}\bin\calculator-rs.previous.exe"
Type: files; Name: "{app}\bin\calculator-rs.exe.update-lock"
Type: dirifempty; Name: "{app}\bin"

[Code]
const
  OwnershipKey = 'Software\calculator-rs\Desktop';
  UninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\calculator-rs.Desktop_is1';
  CalculatorKey = 'Software\Microsoft\Windows\CurrentVersion\Explorer\AppKey\18';

var
  LegacyInstall: Boolean;

function IsLegacyDirectory(Dir: String): Boolean;
var
  Marker: AnsiString;
begin
  Result := FileExists(Dir + '\bin\calculator-rs.exe') and
    FileExists(Dir + '\uninstall.ps1') and
    LoadStringFromFile(Dir + '\install.json', Marker) and
    (Pos('"calculator-rs"', String(Marker)) > 0);
end;

function DirectoryHasContents(Dir: String): Boolean;
var
  Entry: TFindRec;
begin
  Result := False;
  if FindFirst(AddBackslash(Dir) + '*', Entry) then
    try
      repeat
        if (Entry.Name <> '.') and (Entry.Name <> '..') then begin
          Result := True;
          break;
        end;
      until not FindNext(Entry);
    finally
      FindClose(Entry);
    end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Dir, Registered: String;
begin
  Dir := ExpandConstant('{app}');
  Result := '';
  if RegQueryStringValue(HKCU, UninstallKey, 'InstallLocation', Registered) then begin
    if CompareText(RemoveBackslashUnlessRoot(Registered), RemoveBackslashUnlessRoot(Dir)) <> 0 then
      Result := CustomMessage('DirectoryChanged');
    exit;
  end;
  LegacyInstall := IsLegacyDirectory(Dir);
  if DirectoryHasContents(Dir) and not LegacyInstall then
    Result := CustomMessage('DirectoryConflict');
end;

function RemovePathEntry(Existing, Bin: String; var Found: Boolean): String;
var
  Part: String;
  Separator: Integer;
begin
  Result := '';
  Found := False;
  while Existing <> '' do begin
    Separator := Pos(';', Existing);
    if Separator = 0 then Separator := Length(Existing) + 1;
    Part := Copy(Existing, 1, Separator - 1);
    Delete(Existing, 1, Separator);
    if CompareText(RemoveBackslashUnlessRoot(Trim(Part)), Bin) = 0 then
      Found := True
    else if Part <> '' then begin
      if Result <> '' then Result := Result + ';';
      Result := Result + Part;
    end;
  end;
end;

procedure CurStepChanged(Step: TSetupStep);
var
  Existing, Bin, Clean, Owned, Previous: String;
  Found: Boolean;
begin
  if Step <> ssDone then exit;
  if WizardIsTaskSelected('calculatorkey') then begin
    if not RegValueExists(HKCU, OwnershipKey, 'CalculatorKeyOwned') then begin
      if RegQueryStringValue(HKCU, CalculatorKey, 'ShellExecute', Previous) then
        RegWriteStringValue(HKCU, OwnershipKey, 'PreviousCalculatorKey', Previous);
      RegWriteStringValue(HKCU, OwnershipKey, 'CalculatorKeyOwned', ExpandConstant('{app}\bin\calculator-rs.exe'));
    end;
    RegWriteStringValue(HKCU, CalculatorKey, 'ShellExecute', ExpandConstant('{app}\bin\calculator-rs.exe'));
  end;
  Bin := ExpandConstant('{app}\bin');
  RegQueryStringValue(HKCU, 'Environment', 'Path', Existing);
  Clean := RemovePathEntry(Existing, Bin, Found);
  if WizardIsTaskSelected('userpath') and not Found then begin
    if Clean <> '' then Clean := Clean + ';';
    if RegWriteExpandStringValue(HKCU, 'Environment', 'Path', Clean + Bin) then
      RegWriteStringValue(HKCU, OwnershipKey, 'OwnedPath', Bin);
  end else if LegacyInstall and Found then
    RegWriteStringValue(HKCU, OwnershipKey, 'OwnedPath', Bin)
  else if not WizardIsTaskSelected('userpath') and
      RegQueryStringValue(HKCU, OwnershipKey, 'OwnedPath', Owned) and
      (CompareText(Owned, Bin) = 0) then begin
    if not Found or RegWriteExpandStringValue(HKCU, 'Environment', 'Path', Clean) then
      RegDeleteValue(HKCU, OwnershipKey, 'OwnedPath');
  end;
  if LegacyInstall then begin
    DeleteFile(ExpandConstant('{app}\install.json'));
    DeleteFile(ExpandConstant('{app}\uninstall.ps1'));
  end;
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Bin, Owned, Existing, Clean, Current, Previous: String;
  Found: Boolean;
begin
  if Step <> usPostUninstall then exit;
  if RegQueryStringValue(HKCU, OwnershipKey, 'CalculatorKeyOwned', Owned) then begin
    if RegQueryStringValue(HKCU, CalculatorKey, 'ShellExecute', Current) and
       (CompareText(Current, Owned) = 0) then begin
      if RegQueryStringValue(HKCU, OwnershipKey, 'PreviousCalculatorKey', Previous) then
        RegWriteStringValue(HKCU, CalculatorKey, 'ShellExecute', Previous)
      else
        RegDeleteValue(HKCU, CalculatorKey, 'ShellExecute');
    end;
    RegDeleteValue(HKCU, OwnershipKey, 'PreviousCalculatorKey');
    RegDeleteValue(HKCU, OwnershipKey, 'CalculatorKeyOwned');
  end;
  Bin := ExpandConstant('{app}\bin');
  if RegQueryStringValue(HKCU, OwnershipKey, 'OwnedPath', Owned) and (CompareText(Owned, Bin) = 0) then begin
    RegQueryStringValue(HKCU, 'Environment', 'Path', Existing);
    Clean := RemovePathEntry(Existing, Bin, Found);
    if not Found or RegWriteExpandStringValue(HKCU, 'Environment', 'Path', Clean) then
      RegDeleteValue(HKCU, OwnershipKey, 'OwnedPath');
    RegDeleteKeyIfEmpty(HKCU, OwnershipKey);
  end;
end;
