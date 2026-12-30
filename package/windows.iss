[Setup]
AppName=نویسا (Nevisa)
AppVersion=0.4.0
SetupIconFile=..\assets\nevisa.ico
UninstallDisplayIcon={app}\nevisa.ico
DefaultDirName={localappdata}\Programs\Nevisa
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=Nevisa-Setup
[Files]
Source: "..\assets\nevisa.ico"; DestDir: "{app}"
Source: "..\target\release\nevisa-desktop.exe"; DestDir: "{app}"
[Icons]
Name: "{userprograms}\Nevisa"; Filename: "{app}\nevisa-desktop.exe"; IconFilename: "{app}\nevisa.ico"
