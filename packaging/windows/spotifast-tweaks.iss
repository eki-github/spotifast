; The setup program of Spotifast Tweaks, built with Inno Setup 6.3 or later:
;
;   iscc /DVersion=0.19.0-plus.2 /DBinary=...\spotifast.exe ^
;        /DOutputDir=dist packaging\windows\spotifast-tweaks.iss
;
; It installs beside upstream's Spotifast and shares nothing with it: another
; AppId, folder, shortcuts, startup entry and link class. The
; spotifast-portable.txt marker makes the app keep its settings in
; spotifast-data inside its own folder, filled the first time from a copy of
; an installed Spotifast's settings and sign-in. Without it both programs
; would write the same files, and only one could run at a time.
;
; It needs no administrator rights. Upstream's spotifast.iss is left as it is,
; so that merging upstream stays simple.

#ifndef Version
  #error Version must be defined on the ISCC command line
#endif
#ifndef Binary
  #error Binary must be defined on the ISCC command line
#endif
#ifndef OutputDir
  #error OutputDir must be defined on the ISCC command line
#endif

#define AppName "Spotifast Tweaks"
#define AppExeName "spotifast.exe"
#define LinkClass "SpotifastTweaks.spotify"
#define Repository "https://github.com/eki-github/spotifast"

; The file version has to be numbers: 0.19.0-plus.2 becomes 0.19.0.2.
#define Plus Pos("-plus.", Version)
#if Plus > 0
  #define NumericVersion Copy(Version, 1, Plus - 1) + "." + Copy(Version, Plus + 6)
#else
  #define NumericVersion Version + ".0"
#endif

[Setup]
; Never change: this is how Windows tells an update from a new program.
AppId={{5BA8407A-4AB9-48B4-BFBF-29D14415B1BC}
AppName={#AppName}
AppVersion={#Version}
AppVerName={#AppName} {#Version}
AppPublisher={#AppName}
AppPublisherURL={#Repository}
AppSupportURL={#Repository}/issues
AppUpdatesURL={#Repository}/releases
DefaultDirName={localappdata}\Programs\{#AppName}
DisableProgramGroupPage=yes
; A folder that holds the unpacked .zip is a fine place: its settings stay.
DirExistsWarning=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
LicenseFile=..\..\LICENSE
OutputDir={#OutputDir}
OutputBaseFilename=spotifast-tweaks-x86_64-pc-windows-msvc-setup
SetupIconFile=spotifast.ico
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; PrepareToInstall closes a running copy; the Restart Manager would only ask
; it to, and the app may stay in the tray.
CloseApplications=no
UninstallDisplayName={#AppName}
UninstallDisplayIcon={app}\{#AppExeName}
VersionInfoVersion={#NumericVersion}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "polish"; MessagesFile: "compiler:Languages\Polish.isl"

[CustomMessages]
english.Running=Spotifast Tweaks is still running and could not be closed. Quit it and try again.
polish.Running=Spotifast Tweaks nadal działa i nie udało się go zamknąć. Zamknij program i spróbuj ponownie.
english.CloseFirst=Spotifast Tweaks is running. Close it and continue?
polish.CloseFirst=Spotifast Tweaks jest uruchomiony. Zamknąć go i kontynuować?
english.DeleteSettings=Delete the settings of Spotifast Tweaks too?%n%nChoose No to keep them for a later installation. An original Spotifast is not affected.
polish.DeleteSettings=Usunąć też ustawienia Spotifast Tweaks?%n%nWybierz Nie, aby zachować je na przyszłą instalację. Oryginalny Spotifast pozostanie bez zmian.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#Binary}"; DestDir: "{app}"; DestName: "{#AppExeName}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\spotifast-portable.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExeName}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Registry]
; Offered for spotify: links under Settings > Apps > Default apps, without
; taking them from the program that opens them now.
Root: HKCU; Subkey: "Software\Classes\{#LinkClass}"; ValueType: string; ValueName: ""; ValueData: "URL:Spotify link"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\{#LinkClass}"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\{#LinkClass}\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExeName}"",0"
Root: HKCU; Subkey: "Software\Classes\{#LinkClass}\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExeName}"" ""%1"""
Root: HKCU; Subkey: "Software\{#AppName}"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\{#AppName}\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "{#AppName}"
Root: HKCU; Subkey: "Software\{#AppName}\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "A native Spotify client"
Root: HKCU; Subkey: "Software\{#AppName}\Capabilities\URLAssociations"; ValueType: string; ValueName: "spotify"; ValueData: "{#LinkClass}"
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "{#AppName}"; ValueData: "Software\{#AppName}\Capabilities"; Flags: uninsdeletevalue

[Run]
Filename: "{app}\{#AppExeName}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';

// Windows denies write access to a running executable. Nothing is written.
function InstalledCopyBusy: Boolean;
var
  Exe: String;
  Probe: TFileStream;
begin
  Result := False;
  Exe := ExpandConstant('{app}\{#AppExeName}');
  if not FileExists(Exe) then
    Exit;
  try
    Probe := TFileStream.Create(Exe, fmOpenReadWrite or fmShareExclusive);
    Probe.Free;
  except
    Result := True;
  end;
end;

// Closes the copy in this folder. The original and a copy elsewhere have the
// same file name, so never close one by name alone.
procedure CloseInstalledCopy;
var
  Locator, Services, Processes, Process, Path: Variant;
  Index: Integer;
  Exe: String;
begin
  Exe := ExpandConstant('{app}\{#AppExeName}');
  try
    Locator := CreateOleObject('WbemScripting.SWbemLocator');
    Services := Locator.ConnectServer('', 'root\CIMV2');
    Processes := Services.ExecQuery('SELECT * FROM Win32_Process WHERE Name = ''{#AppExeName}''');
    for Index := 0 to Processes.Count - 1 do begin
      Process := Processes.ItemIndex(Index);
      Path := Process.ExecutablePath;
      if not VarIsNull(Path) then
        if CompareText(Path, Exe) = 0 then
          Log('Closing the installed copy: result ' + IntToStr(Process.Terminate(0)));
    end;
  except
    Log('Could not close the installed copy: ' + GetExceptionMessage);
  end;
  for Index := 1 to 25 do begin
    if not InstalledCopyBusy then
      Exit;
    Sleep(200);
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  if not InstalledCopyBusy then
    Exit;
  if SuppressibleMsgBox(CustomMessage('CloseFirst'), mbConfirmation, MB_YESNO, IDYES) = IDYES then
    CloseInstalledCopy;
  if InstalledCopyBusy then
    Result := CustomMessage('Running');
end;

function InitializeUninstall: Boolean;
begin
  Result := True;
  if not InstalledCopyBusy then
    Exit;
  if SuppressibleMsgBox(CustomMessage('CloseFirst'), mbConfirmation, MB_YESNO, IDYES) = IDYES then
    CloseInstalledCopy;
  Result := not InstalledCopyBusy;
  if not Result then
    SuppressibleMsgBox(CustomMessage('Running'), mbError, MB_OK, IDOK);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Command, Data: String;
begin
  if CurUninstallStep = usUninstall then begin
    // The app writes its own startup entry, so Setup has to look for it.
    if RegQueryStringValue(HKCU, RunKey, '{#AppName}', Command) then
      if Pos(Lowercase(ExpandConstant('{app}\{#AppExeName}')), Lowercase(Command)) > 0 then
        RegDeleteValue(HKCU, RunKey, '{#AppName}');
  end;
  if CurUninstallStep = usPostUninstall then begin
    Data := ExpandConstant('{app}\spotifast-data');
    if DirExists(Data) then
      if SuppressibleMsgBox(CustomMessage('DeleteSettings'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES then begin
        DelTree(Data, True, True, True);
        RemoveDir(ExpandConstant('{app}'));
      end;
  end;
end;
