[Setup]
AppName=نویسا (Nevisa)
AppVersion=0.6.0
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=..\assets\nevisa.ico
UninstallDisplayIcon={app}\nevisa.ico
DefaultDirName={localappdata}\Programs\Nevisa
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=Nevisa-Setup
[Files]
Source: "..\assets\*-LICENSE"; DestDir: "{app}"
Source: "..\vendor\tinyasr\LICENSE"; DestDir: "{app}"; DestName: "tinyasr-LICENSE"
Source: "..\assets\nevisa.ico"; DestDir: "{app}"
Source: "..\target\release\nevisa-desktop.exe"; DestDir: "{app}"
[Icons]
Name: "{userprograms}\Nevisa"; Filename: "{app}\nevisa-desktop.exe"; IconFilename: "{app}\nevisa.ico"
