; Stays one file over 150 lines: it is the Windows installer that release.yml builds with iscc, so a split
; adds risk to the release path.
; mootx01-setup.iss — Inno Setup script for MOOTx01 on Windows.
;
; Produces a single mootx01-<version>-windows-<arch>-setup.exe that:
;   1. Places mootx01.exe, moot-mgr.exe, mootai.exe and DirectML.dll
;      into {app}: MOOTX01_INSTALL_DIR when that variable is set and not
;      empty, else {%USERPROFILE}\.mootx01\bin. The ONNX Runtime lib\ and
;      the share\ folders go beside {app} under its parent ({app}\..\lib,
;      {app}\..\share), as install.ps1 places them
;      (the product-wide binary contract shared with install.ps1 and
;      `mootx01 upgrade` — NOT {userappdata}, which is Roaming AppData)
;   2. Runs `mootx01 install` as a post-install step so the user can
;      select which AI clients to wire (interactive terminal picker)
;
; Build:
;   iscc.exe /DMyAppVersion=1.0.0 /DArch=x86_64 mootx01-setup.iss
;
; The binaries (mootx01.exe, moot-mgr.exe, mootai.exe, DirectML.dll)
; must be in the same directory
; as this script, or pass /DBinDir=path\to\binaries.

#ifndef MyAppVersion
  #define MyAppVersion "1.0.0"
#endif
#ifndef Arch
  #define Arch "x86_64"
#endif
#ifndef BinDir
  #define BinDir "."
#endif
#define OrtLibrarySubcommand "models ort-library"

[Setup]
AppId={{E3A7B1C9-4D2F-4E8A-B5C6-1F9D0A2E3B4C}
AppName=MOOTx01
AppVersion={#MyAppVersion}
AppPublisher=Codedaptive LLC
AppPublisherURL=https://github.com/codedaptive/mootx01-ce
AppSupportURL=https://github.com/codedaptive/mootx01-ce/issues
LicenseFile=..\..\LICENSE
; The value of MOOTX01_INSTALL_DIR, used as is, when it is set and not empty:
; install.ps1 and scripts/install.ps1 choose the install dir the same way.
DefaultDirName={%MOOTX01_INSTALL_DIR|{%USERPROFILE}\.mootx01\bin}
UsePreviousAppDir=no
DisableProgramGroupPage=yes
DisableDirPage=yes
PrivilegesRequired=lowest
OutputBaseFilename=mootx01-{#MyAppVersion}-windows-{#Arch}-setup
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
WizardSizePercent=110
SetupIconFile=compiler:SetupClassicIcon.ico
UninstallDisplayIcon={app}\mootx01.exe
ChangesEnvironment=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Files]
Source: "{#BinDir}\mootx01.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#BinDir}\moot-mgr.exe"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#BinDir}\mootai.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#BinDir}\DirectML.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#BinDir}\share\*"; \
  DestDir: "{app}\..\share"; \
  Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#BinDir}\lib\*"; DestDir: "{app}\..\lib"; Flags: ignoreversion recursesubdirs createallsubdirs

[InstallDelete]
; Remove stray binaries left in the Roaming AppData bin directory, so PATH
; cannot resolve a stale copy. A leftover Roaming PATH entry, if any, is
; harmless once these are gone.
; [InstallDelete] runs before [Files], so an entry cannot remove a file
; [Files] has just placed. Unless MOOTX01_INSTALL_DIR names the
; {userappdata}\.mootx01\bin folder itself, no file named here is one [Files]
; places in {app} (MOOTX01_INSTALL_DIR, else {%USERPROFILE}\.mootx01\bin).
; The fact-extraction worker entries clear a copy of that worker from the
; Roaming folder and from {app}, so no worker binary that mootx01 does not run
; is left beside mootx01.exe.
Type: files; Name: "{userappdata}\.mootx01\bin\mootx01.exe"
Type: files; Name: "{userappdata}\.mootx01\bin\moot-mgr.exe"
Type: files; Name: "{userappdata}\.mootx01\bin\moot-nuextract-worker.exe"
Type: files; Name: "{app}\moot-nuextract-worker.exe"

[Registry]
; Uninstall takes {app} off the user PATH in code (CurUninstallStepChanged):
; Flags: uninsdeletevalue or uninsclearvalue here would delete or clear the
; whole user Path value.
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "Path"; \
  ValueData: "{olddata};{app}"; Flags: preservestringtype; Check: NeedsAddPath(ExpandConstant('{app}'))

[Run]
; After files are placed, launch the interactive client wiring in a
; terminal window. The user sees the same numbered picker that
; `mootx01 install` shows in PowerShell — detection, selection, wiring.
; Launched via `cmd /c start` rather than spawning mootx01.exe directly under
; nowait: a direct spawn created the console without foreground focus and could
; land behind the closing wizard. Foreground activation is not guaranteed on
; every Windows build (see NextButtonClick).
Filename: "{cmd}"; Parameters: "/c start ""MOOTx01 Setup"" ""{app}\mootx01.exe"" install"; \
  Description: "Run MOOTx01 setup now to connect your AI clients - required (opens a terminal)"; \
  Flags: postinstall nowait skipifsilent runasoriginaluser

[UninstallDelete]
; The whole %USERPROFILE%\.mootx01 tree (the default-layout binaries, share\,
; lib\, features.env and the codex-memory state) is removed in every layout.
; For a custom MOOTX01_INSTALL_DIR, Setup also removes only its own binaries
; from {app}, and each of {app} and its share\ and lib\
; siblings only when empty, so a custom folder outside the tree, and its
; parent, keep everything Setup did not place. The binaries carry no Check
; because `mootx01 upgrade` can rewrite them after Setup ran. Estate data under %LOCALAPPDATA%\com.mootx01.ce stays
; (the uninstall message notes this).
; These entries run unless `mootx01 uninstall --yes` failed in
; CurUninstallStepChanged(usUninstall), which raises before any of them; a
; missing mootx01.exe skips that step.
Type: filesandordirs; Name: "{%USERPROFILE}\.mootx01"
Type: files; Name: "{app}\mootx01.exe"
Type: files; Name: "{app}\moot-mgr.exe"
Type: files; Name: "{app}\mootai.exe"
Type: files; Name: "{app}\DirectML.dll"
Type: dirifempty; Name: "{app}"
Type: dirifempty; Name: "{app}\..\share"
Type: dirifempty; Name: "{app}\..\lib"

[Messages]
WelcomeLabel1=Welcome to MOOTx01 Setup
WelcomeLabel2=MOOTx01 gives your AI tools a persistent, private memory that lives on your machine.%n%nThis will install MOOTx01 and let you connect your AI clients.%n%nClick Next to continue.
FinishedLabel=MOOTx01 has been installed.%n%nIf you checked "Connect AI clients," a terminal window will open to let you select which clients to wire.%n%nYour estate data is stored at %LOCALAPPDATA%\com.mootx01.ce and stays on this machine.

[Code]
// Splits a PATH value on ';' and returns its entries, empty entries dropped.
function UserPathEntries(Value: string): TArrayOfString;
var
  Rest, Part: string;
  Sep, N: Integer;
begin
  N := 0;
  SetArrayLength(Result, 0);
  Rest := Value;
  while Rest <> '' do
  begin
    Sep := Pos(';', Rest);
    if Sep = 0 then
    begin
      Part := Rest;
      Rest := '';
    end
    else
    begin
      Part := Copy(Rest, 1, Sep - 1);
      Rest := Copy(Rest, Sep + 1, Length(Rest));
    end;
    if Part <> '' then
    begin
      SetArrayLength(Result, N + 1);
      Result[N] := Part;
      N := N + 1;
    end;
  end;
end;

// True when two PATH entries name the same directory: case-insensitive,
// a trailing backslash ignored.
function SamePathEntry(A, B: string): Boolean;
begin
  Result := CompareText(RemoveBackslash(A), RemoveBackslash(B)) = 0;
end;

// Removes Dir, and AltDir when it is not empty, from the user PATH. Writes the
// value back only when it removed an entry; the rewritten value drops empty
// entries. RegWriteStringValue keeps an existing REG_EXPAND_SZ value's type.
procedure RemoveFromUserPath(Dir, AltDir: string);
var
  Entries: TArrayOfString;
  OrigPath, Kept: string;
  Removed: Boolean;
  I: Integer;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', OrigPath) then
    exit;
  Entries := UserPathEntries(OrigPath);
  Kept := '';
  Removed := False;
  for I := 0 to GetArrayLength(Entries) - 1 do
  begin
    if SamePathEntry(Entries[I], Dir) or
       ((AltDir <> '') and SamePathEntry(Entries[I], AltDir)) then
      Removed := True
    else if Kept = '' then
      Kept := Entries[I]
    else
      Kept := Kept + ';' + Entries[I];
  end;
  if Removed then
    RegWriteStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', Kept);
end;

function PathKindRefused: Boolean;
var
  OrigPath: string;
begin
  Result := RegValueExists(HKEY_CURRENT_USER, 'Environment', 'Path') and
    not RegQueryStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', OrigPath);
end;

function UserPathKind: string;
var
  Text: string;
  Bytes: AnsiString;
  Number: Cardinal;
begin
  if RegQueryMultiStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', Text) then
    Result := 'MultiString'
  else if RegQueryDWordValue(HKEY_CURRENT_USER, 'Environment', 'Path', Number) then
    Result := 'DWord'
  else if RegQueryBinaryValue(HKEY_CURRENT_USER, 'Environment', 'Path', Bytes) then
    Result := 'Binary'
  else
    Result := 'Unknown';
end;

procedure WarnPathKindRefused;
var
  Line: string;
begin
  if not PathKindRefused then
    exit;
  Line := 'mootx01-setup: warning: user PATH: HKCU\Environment\Path is a ' + UserPathKind +
    ' registry value, not String (REG_SZ) or ExpandString (REG_EXPAND_SZ); it was left unchanged. ' +
    'Make it a String or ExpandString value, then run mootx01-setup again.';
  Log(Line);
  if not WizardSilent then
    SuppressibleMsgBox(Line, mbError, MB_OK, IDOK);
end;

function NeedsAddPath(Param: string): Boolean;
var
  Entries: TArrayOfString;
  OrigPath: string;
  I: Integer;
begin
  Result := False;
  if PathKindRefused then
    exit;
  Result := True;
  if not RegQueryStringValue(HKEY_CURRENT_USER,
    'Environment', 'Path', OrigPath) then
    exit;
  Entries := UserPathEntries(OrigPath);
  for I := 0 to GetArrayLength(Entries) - 1 do
    if SamePathEntry(Entries[I], Param) then
    begin
      Result := False;
      exit;
    end;
end;

// Takes the %LOCALAPPDATA%\Programs\mootx01 install off the user PATH, unless
// it is InstallDir, and tells the user its folders can be removed.
procedure RemoveOldInstallFromUserPath(InstallDir: string);
var
  Base, Programs, OldDir, Line: string;
begin
  Base := GetEnv('LOCALAPPDATA');
  if Trim(Base) = '' then
    Base := GetEnv('USERPROFILE') + '\AppData\Local';
  Programs := AddBackslash(Base) + 'Programs';
  OldDir := Programs + '\mootx01';
  if SamePathEntry(OldDir, InstallDir) then
    exit;
  RemoveFromUserPath(OldDir, '%LOCALAPPDATA%\Programs\mootx01');
  if DirExists(OldDir) then
  begin
    Line := 'An earlier mootx01 install left ' + OldDir + ', ' + Programs + '\share and ' +
      Programs + '\lib; this install no longer uses them, and you can remove them.';
    Log(Line);
    SuppressibleMsgBox(Line, mbInformation, MB_OK, IDOK);
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  OrtPath: string;
  ResultCode: Integer;
begin
  if CurStep <> ssPostInstall then
    exit;
  WarnPathKindRefused;
  RemoveOldInstallFromUserPath(ExpandConstant('{app}'));
  OrtPath := ExtractFileDir(ExpandConstant('{app}')) + '\lib\onnxruntime.dll';
  if not ExecAsOriginalUser(ExpandConstant('{app}\mootx01.exe'),
    '{#OrtLibrarySubcommand} "' + OrtPath + '"', '', SW_HIDE,
    ewWaitUntilTerminated, ResultCode) then
  begin
    Log('mootx01.exe {#OrtLibrarySubcommand} did not start: ' + SysErrorMessage(ResultCode));
    ResultCode := 1;
  end;
  case ResultCode of
    0: Log('mootx01.exe {#OrtLibrarySubcommand} "' + OrtPath + '" succeeded');
    1:
      begin
        Log('mootx01.exe {#OrtLibrarySubcommand} "' + OrtPath + '" failed (exit 1)');
        SuppressibleMsgBox('MOOTx01 could not set its ONNX Runtime library.' + #13#10 + #13#10 +
          'Set it later in a terminal with:' + #13#10 +
          'mootx01 {#OrtLibrarySubcommand} "' + OrtPath + '"',
          mbInformation, MB_OK, IDOK);
      end;
  else
    begin
      Log('mootx01.exe {#OrtLibrarySubcommand} "' + OrtPath + '" failed (exit ' + IntToStr(ResultCode) + ')');
      SuppressibleMsgBox('MOOTx01 setup could not set its ONNX Runtime library (exit ' +
        IntToStr(ResultCode) + '). The installation is incomplete; run this setup again.',
        mbError, MB_OK, IDOK);
    end;
  end;
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if (CurPageID = wpFinished) and (not WizardSilent) and
     (WizardForm.RunList.Items.Count > 0) and WizardForm.RunList.Checked[0] then
    MsgBox('A terminal window will now open to finish MOOTx01 setup ' +
           '(connect your AI clients).' + #13#10 + #13#10 +
           'Continue in the terminal - it may open BEHIND other windows; ' +
           'check the taskbar for a new terminal.',
           mbInformation, MB_OK);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  ResultCode: Integer;
  Exe, Msg: string;
begin
  // `mootx01 uninstall --yes` runs at usUninstall: after the user confirmed
  // the uninstall and before Inno removes any file. On any non-zero exit, or
  // when it cannot start, the handler raises, so the uninstall stops with
  // every file and the PATH entry in place. A missing mootx01.exe is logged,
  // and the uninstall goes on.
  if CurUninstallStep = usUninstall then
  begin
    Exe := ExpandConstant('{app}\mootx01.exe');
    if not FileExists(Exe) then
    begin
      Msg := 'mootx01.exe was not found in the install folder (' + Exe + '), so the ' +
        'AI client wiring and the scheduled tasks were not cleaned up. The uninstall continues.';
      Log(Msg);
      SuppressibleMsgBox(Msg, mbInformation, MB_OK, IDOK);
      exit;
    end;
    if not Exec(Exe, 'uninstall --yes', '', SW_HIDE, ewWaitUntilTerminated, ResultCode) then
      Msg := 'mootx01 uninstall --yes did not start: ' + SysErrorMessage(ResultCode)
    else if ResultCode <> 0 then
      Msg := 'mootx01 uninstall --yes failed (exit ' + IntToStr(ResultCode) + ')'
    else
    begin
      Log('mootx01 uninstall --yes succeeded');
      exit;
    end;
    Msg := Msg + '.' + #13#10 + #13#10 +
      'The MOOTx01 uninstall stopped and nothing was removed. ' +
      'Run mootx01 uninstall --yes in a terminal to see why.';
    Log(Msg);
    SuppressibleMsgBox(Msg, mbError, MB_OK, IDOK);
    RaiseException(Msg);
  end
  else if CurUninstallStep = usPostUninstall then
  begin
    // Only the {app} entry: `mootx01 uninstall --yes` leaves PATH alone, and the
    // [Registry] entry cannot take one entry out of the user Path value.
    RemoveFromUserPath(ExpandConstant('{app}'), '');
    if not UninstallSilent then
      MsgBox('MOOTx01 has been removed.' + #13#10 + #13#10 +
             'Your estate data at %LOCALAPPDATA%\com.mootx01.ce was not deleted. ' +
             'Remove that folder manually if you want to erase your data.',
             mbInformation, MB_OK);
  end;
end;
