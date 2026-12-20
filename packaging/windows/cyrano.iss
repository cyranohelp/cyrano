; The setup program of the desktop app on Windows, for Inno Setup 7, which
; make-setup-program.ps1 compiles with the defines Version, the workspace's
; version, Binary, the release build of cyrano.exe, Icon, the setup program's
; icon, and OutputDirectory.
;
; It installs the desktop app for the user who runs it, with no administrator
; rights and no prompt of User Account Control, in
; %LOCALAPPDATA%\Programs\Cyrano, as Cyrano.exe, so that Task Manager, which
; names a startup app by its file's name, says Cyrano. It adds a Start menu
; entry, an uninstaller that Settings lists under Apps, Installed apps, and the
; value of the user's run key that starts the desktop app at every login, which
; it writes at every install. The approval of that value, which the startup apps
; of Windows's Settings, Task Manager and the desktop app's own settings window
; switch, is the user's: the setup program never touches it. It then starts the
; desktop app, whose first start opens the setup wizard. Over an installed
; version it first closes the running desktop app, through Windows's Restart
; Manager, and starts the new one at the end.
;
; Its pages, its uninstaller and its messages are Inno Setup's own, in the
; language of Windows's display among the desktop app's eight, else in
; English: it has no text of its own to translate.
;
; Removing it removes the program, the Start menu entry and the run key's value,
; and leaves the user's configuration, memory and secrets in
; %LOCALAPPDATA%\Cyrano and Credential Manager, as removing the .deb and moving
; the macOS app to the bin leave the user's own.

#ifndef Version
  #error Compile with /DVersion=<version>
#endif

[Setup]
; Identifies the desktop app's installation for every version: never change it.
AppId={{E6EFE8C4-6EF1-49C1-9127-3DA2C46310FE}
AppName=Cyrano
AppVersion={#Version}
; The publisher as the .deb's maintainer and the macOS bundle's identifier
; name it, which the executable's version information names too.
AppPublisher=Cyrano
AppPublisherURL=https://cyrano.help
AppSupportURL=https://cyrano.help
AppUpdatesURL=https://cyrano.help
VersionInfoVersion={#Version}
VersionInfoCompany=Cyrano
VersionInfoProductName=Cyrano
VersionInfoProductVersion={#Version}
; For the user who runs it only: {autopf} is then %LOCALAPPDATA%\Programs, and
; {autoprograms} the user's own Start menu.
PrivilegesRequired=lowest
DefaultDirName={autopf}\Cyrano
DisableDirPage=yes
DisableProgramGroupPage=yes
; Windows 11 on x64 only, the one Windows that the desktop app is built and
; tested for.
MinVersion=10.0.22000
SetupArchitecture=x64
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
; The pages follow Windows's display language, with no question.
LanguageDetectionMethod=uilanguage
ShowLanguageDialog=no
WizardStyle=modern dynamic
SetupIconFile={#Icon}
UninstallDisplayIcon={app}\Cyrano.exe
UninstallDisplayName=Cyrano
; The running desktop app holds Cyrano.exe: the setup program closes it, and
; after asking in its Preparing to Install page, unless it runs silently. Its
; own start at the end, rather than the Restart Manager's, starts the new
; version.
CloseApplications=force
RestartApplications=no
OutputDir={#OutputDirectory}
OutputBaseFilename=CyranoSetup-{#Version}
Compression=lzma2/max
SolidCompression=yes

; English first: the language when Windows's is none of the others.
[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "it"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "lt"; MessagesFile: "compiler:Languages\Lithuanian.isl"
Name: "pl"; MessagesFile: "compiler:Languages\Polish.isl"
Name: "pt"; MessagesFile: "compiler:Languages\Portuguese.isl"

[Files]
Source: "{#Binary}"; DestDir: "{app}"; DestName: "Cyrano.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Cyrano"; Filename: "{app}\Cyrano.exe"

; The value that Windows runs at the user's login, whose presence the desktop
; app's start at login reads.
[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Cyrano"; ValueData: """{app}\Cyrano.exe"""; Flags: uninsdeletevalue

; Also when the setup program runs silently, so that an update installed so
; starts the new version.
[Run]
Filename: "{app}\Cyrano.exe"; Description: "{cm:LaunchProgram,Cyrano}"; Flags: nowait postinstall

[Code]
// The uninstaller has no Restart Manager: it ends every process that runs
// from the installation's Cyrano.exe, the desktop app's and its settings
// window's, before it removes the file, and waits for them to end, for at
// most five seconds. Only that file's processes: not those of a build of
// cyrano.exe elsewhere.
procedure EndDesktopAppProcesses();
var
  Locator, Service, Processes: Variant;
  Query: String;
  ProcessIndex, Attempt: Integer;
begin
  Query := ExpandConstant('{app}\Cyrano.exe');
  StringChangeEx(Query, '\', '\\', True);
  StringChangeEx(Query, '''', '\''', True);
  Query := 'SELECT * FROM Win32_Process WHERE ExecutablePath = ''' + Query + '''';
  Locator := CreateOleObject('WbemScripting.SWbemLocator');
  Service := Locator.ConnectServer('.', 'root\CIMV2');
  Processes := Service.ExecQuery(Query);
  for ProcessIndex := 0 to Processes.Count - 1 do
    try
      Processes.ItemIndex(ProcessIndex).Terminate();
    except
      // The settings window's process ends with the desktop app's, maybe
      // before its own turn: the wait below checks that all have ended.
    end;
  for Attempt := 1 to 50 do
  begin
    if Service.ExecQuery(Query).Count = 0 then
      Exit;
    Sleep(100);
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    EndDesktopAppProcesses();
end;
