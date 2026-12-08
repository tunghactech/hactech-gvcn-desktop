[Setup]
AppName=HACTECH GVCN Desktop
AppVersion=2.2.1
AppPublisher=HACTECH Khoa CNTT
DefaultDirName={autopf}\HactechGVCN
DefaultGroupName=HACTECH GVCN Desktop
OutputDir=..\dist
OutputBaseFilename=HactechGVCN-Setup-2.2.1
Compression=lzma
SolidCompression=yes
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Tạo biểu tượng ngoài màn hình Desktop"; GroupDescription: "Tùy chọn:"

[Files]
Source: "..\target\release\hactech-gvcn-desktop.exe"; DestDir: "{app}"; DestName: "HactechGVCN.exe"; Flags: ignoreversion

[Icons]
Name: "{group}\HACTECH GVCN Desktop"; Filename: "{app}\HactechGVCN.exe"
Name: "{autodesktop}\HACTECH GVCN Desktop"; Filename: "{app}\HactechGVCN.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\HactechGVCN.exe"; Description: "Mở HACTECH GVCN Desktop ngay"; Flags: nowait postinstall skipifsilent
