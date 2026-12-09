#ifndef AppVer
  #define AppVer "0.0.0"
#endif

[Setup]
AppId={{6E1F3A52-9C4B-4D2E-8B7A-5F0C2D9E4A71}
AppName=SpinTech
AppVersion={#AppVer}
AppVerName=SpinTech {#AppVer}
AppPublisher=Matthan Motorsport Supply
AppPublisherURL=https://github.com/matthanmotorsportsupply/spintech
AppSupportURL=https://github.com/matthanmotorsportsupply/spintech/issues
AppUpdatesURL=https://github.com/matthanmotorsportsupply/spintech/releases
DefaultDirName={autopf}\SpinTech
DefaultGroupName=SpinTech
DisableProgramGroupPage=yes
DisableDirPage=auto
DisableReadyPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\out
OutputBaseFilename=SpinTech-Setup-x64
SetupIconFile=..\assets\icon\icon.ico
UninstallDisplayIcon={app}\SpinTech.exe
UninstallDisplayName=SpinTech
WizardStyle=modern
WizardSizePercent=110
WizardImageFile=..\assets\icon\wizard.bmp,..\assets\icon\wizard@2x.bmp
WizardSmallImageFile=..\assets\icon\wizard-small.bmp,..\assets\icon\wizard-small@2x.bmp
Compression=lzma2/ultra64
SolidCompression=yes
CloseApplications=force
RestartApplications=no
VersionInfoVersion={#AppVer}
VersionInfoCompany=Matthan Motorsport Supply
VersionInfoProductName=SpinTech

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktop"; Description: "Create a desktop shortcut"; GroupDescription: "Shortcuts:"

[Files]
Source: "..\target\release\spintech.exe"; DestDir: "{app}"; DestName: "SpinTech.exe"; Flags: ignoreversion

[Icons]
Name: "{group}\SpinTech"; Filename: "{app}\SpinTech.exe"
Name: "{autodesktop}\SpinTech"; Filename: "{app}\SpinTech.exe"; Tasks: desktop

[Run]
Filename: "{app}\SpinTech.exe"; Description: "Launch SpinTech"; Flags: nowait postinstall
