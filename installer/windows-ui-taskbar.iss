#define AppName "Windows UI Taskbar"
#define AppVersion "0.1.0"
#define AppExe "windows-ui-taskbar.exe"

[Setup]
AppId={{BC31096C-9C59-4957-BE34-1B4D6F4A6CB5}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=Windows UI Taskbar
DefaultDirName={localappdata}\Programs\Windows UI Taskbar
DefaultGroupName={#AppName}
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=Windows-UI-Taskbar-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
CloseApplicationsFilter={#AppExe}
UninstallDisplayIcon={app}\{#AppExe}

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"

[Files]
Source: "..\target\release\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"; WorkingDir: "{app}"
Name: "{userdesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExe}"; Description: "Launch {#AppName}"; Flags: postinstall nowait skipifsilent
