#define AppVersion "1.1.2"
[Setup]
AppId={{7987A383-D40C-476A-9E20-83CAC3C1D89A}
AppName=SimLink 4G
AppVersion={#AppVersion}
AppVerName=SimLink 4G {#AppVersion}
DefaultDirName={localappdata}\Programs\SimLink
DefaultGroupName=SimLink
DisableProgramGroupPage=yes
DisableDirPage=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
OutputDir=..\dist
OutputBaseFilename=SimLink-Setup-{#AppVersion}-x64
SetupIconFile=..\assets\simlink.ico
UninstallDisplayIcon={app}\SimLink.exe
CloseApplications=no
AppMutex=Local\SimLink-Desktop-v1
[Tasks]
Name: desktopicon; Description: "Create a desktop shortcut"; GroupDescription: "Shortcuts"
Name: startup; Description: "Start SimLink when I sign in"; GroupDescription: "Shortcuts"; Flags: unchecked
[Files]
Source: "..\dist\SimLink-Portable\SimLink.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\SimLink-Portable\Xuat-Log.cmd"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\SimLink-Portable\platform-tools\adb.exe"; DestDir: "{app}\platform-tools"; Flags: ignoreversion
Source: "..\dist\SimLink-Portable\platform-tools\AdbWinApi.dll"; DestDir: "{app}\platform-tools"; Flags: ignoreversion
Source: "..\dist\SimLink-Portable\platform-tools\AdbWinUsbApi.dll"; DestDir: "{app}\platform-tools"; Flags: ignoreversion
Source: "..\dist\SimLink-Portable\platform-tools\NOTICE.txt"; DestDir: "{app}\platform-tools"; Flags: ignoreversion
Source: "..\dist\SimLink-Portable\platform-tools\source.properties"; DestDir: "{app}\platform-tools"; Flags: ignoreversion
Source: "..\dist\SimLink-Portable\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\SimLink-Portable\TROUBLESHOOTING.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\SimLink-Portable\THIRD_PARTY.txt"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{group}\SimLink 4G"; Filename: "{app}\SimLink.exe"
Name: "{group}\SimLink data"; Filename: "{localappdata}\SimLink"
Name: "{autodesktop}\SimLink 4G"; Filename: "{app}\SimLink.exe"; Tasks: desktopicon
Name: "{userstartup}\SimLink 4G"; Filename: "{app}\SimLink.exe"; Tasks: startup
[Run]
Filename: "{app}\SimLink.exe"; Description: "Open SimLink 4G"; Flags: nowait postinstall skipifsilent
