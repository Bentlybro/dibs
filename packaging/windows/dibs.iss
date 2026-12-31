; The Windows installer. Build: ISCC /DVersion=0.2.0 /DFiles=<folder> dibs.iss
; For you alone, so it needs no administrator. Your board is somewhere else and
; stays, also when you uninstall.

[Setup]
AppId={{7E0C4C0E-5B0E-4E0B-9C1D-D1B5D1B50A11}
AppName=dibs
AppVersion={#Version}
AppPublisher=Bentlybro
DefaultDirName={localappdata}\Programs\dibs
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
; dibs holds this name while it is open, see crates/app/src/single.rs.
AppMutex=dibs-is-open
ChangesEnvironment=yes
UninstallDisplayIcon={app}\dibs-app.exe
SetupIconFile=..\..\crates\app\assets\dibs.ico
OutputBaseFilename=dibs-{#Version}-windows-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Files]
Source: "{#Files}\*"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\dibs"; Filename: "{app}\dibs-app.exe"

[Registry]
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{app}"; Check: NotOnPath

[Run]
Filename: "{app}\START-HERE.txt"; Description: "Read the start guide"; Flags: postinstall shellexec skipifsilent unchecked
Filename: "{app}\dibs-app.exe"; Description: "Open dibs"; Flags: postinstall nowait skipifsilent

[Code]
function UserPath(): String;
begin
  if not RegQueryStringValue(HKCU, 'Environment', 'Path', Result) then
    Result := '';
end;

function NotOnPath(): Boolean;
begin
  Result := Pos(';' + Lowercase(ExpandConstant('{app}')) + ';', ';' + Lowercase(UserPath()) + ';') = 0;
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Path: String;
  At: Integer;
begin
  if Step <> usPostUninstall then
    exit;
  Path := ';' + UserPath() + ';';
  At := Pos(';' + Lowercase(ExpandConstant('{app}')) + ';', Lowercase(Path));
  if At = 0 then
    exit;
  Delete(Path, At, Length(ExpandConstant('{app}')) + 1);
  { The two we added at the ends. }
  Path := Copy(Path, 2, Length(Path) - 2);
  RegWriteExpandStringValue(HKCU, 'Environment', 'Path', Path);
end;
