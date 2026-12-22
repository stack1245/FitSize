#if AppArch == "x64"
  #define Platform "x64compatible"
#elif AppArch == "arm64"
  #define Platform "arm64"
#else
  #error AppArch must be x64 or arm64
#endif
#define MenuKey "Software\Classes\*\shell\FitSize"
#define HasKorean FileExists(AddBackslash(CompilerPath) + "Languages\Korean.isl")

[Setup]
AppId={{293636ED-DF86-493B-813B-33B03D8B4071}
AppName=FitSize
AppPublisher=stack1245
AppPublisherURL=https://github.com/stack1245/FitSize
AppVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\FitSize
PrivilegesRequired=lowest
ArchitecturesAllowed={#Platform}
ArchitecturesInstallIn64BitMode={#Platform}
OutputDir={#OutputDir}
OutputBaseFilename=FitSize-windows-{#AppArch}-setup
UninstallDisplayIcon={app}\FitSize.exe
WizardStyle=modern
ChangesAssociations=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
#if HasKorean
Name: "korean"; MessagesFile: "compiler:Languages\Korean.isl"
#else
  #pragma message "Warning: Korean.isl unavailable, using English"
#endif

[CustomMessages]
english.MenuTask=Add FitSize to the File Explorer context menu
english.RuntimeMissing=FitSize requires Microsoft Edge WebView2 Runtime. Install it before launching FitSize.%nhttps://developer.microsoft.com/microsoft-edge/webview2/
#if HasKorean
korean.MenuTask=파일 탐색기 오른쪽 클릭 메뉴에 FitSize 추가
korean.RuntimeMissing=FitSize 실행에 Microsoft Edge WebView2 런타임이 필요합니다. 앱을 실행하기 전에 다음 주소에서 설치해 주십시오.%nhttps://developer.microsoft.com/microsoft-edge/webview2/
#endif

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked
Name: "contextmenu"; Description: "{cm:MenuTask}"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "FitSize.exe"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\FitSize"; Filename: "{app}\FitSize.exe"
Name: "{userdesktop}\FitSize"; Filename: "{app}\FitSize.exe"; Tasks: desktopicon

[InstallDelete]
Type: files; Name: "{userdesktop}\FitSize.lnk"; Tasks: not desktopicon; Check: IsUpgrade

[Registry]
; Keep uninstall cleanup active even when the app enables the menu later.
Root: HKCU; Subkey: "{#MenuKey}"; Flags: deletekey dontcreatekey uninsdeletekey
Root: HKCU; Subkey: "{#MenuKey}"; ValueType: string; ValueName: "MUIVerb"; ValueData: "FitSize"; Tasks: contextmenu
Root: HKCU; Subkey: "{#MenuKey}"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\FitSize.exe"; Tasks: contextmenu
Root: HKCU; Subkey: "{#MenuKey}"; ValueType: string; ValueName: "SubCommands"; ValueData: ""; Tasks: contextmenu
Root: HKCU; Subkey: "{#MenuKey}\shell\0"; ValueType: string; ValueName: ""; ValueData: "10MB 이하"; Tasks: contextmenu
Root: HKCU; Subkey: "{#MenuKey}\shell\0\command"; ValueType: string; ValueName: ""; ValueData: """{app}\FitSize.exe"" --preset discord_10mb ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "{#MenuKey}\shell\1"; ValueType: string; ValueName: ""; ValueData: "25MB 이하"; Tasks: contextmenu
Root: HKCU; Subkey: "{#MenuKey}\shell\1\command"; ValueType: string; ValueName: ""; ValueData: """{app}\FitSize.exe"" --preset email_25mb ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "{#MenuKey}\shell\2"; ValueType: string; ValueName: ""; ValueData: "WebP"; Tasks: contextmenu
Root: HKCU; Subkey: "{#MenuKey}\shell\2\command"; ValueType: string; ValueName: ""; ValueData: """{app}\FitSize.exe"" --preset image_format ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "{#MenuKey}\shell\3"; ValueType: string; ValueName: ""; ValueData: "PDF 압축"; Tasks: contextmenu
Root: HKCU; Subkey: "{#MenuKey}\shell\3\command"; ValueType: string; ValueName: ""; ValueData: """{app}\FitSize.exe"" --preset pdf_compress ""%1"""; Tasks: contextmenu

[Run]
Filename: "{app}\FitSize.exe"; Flags: nowait skipifnotsilent; Check: IsAutoUpdate

[Code]
function IsAutoUpdate: Boolean;
begin
  Result := ExpandConstant('{param:FITSIZEUPDATE|0}') = '1';
end;

function IsUpgrade: Boolean;
begin
  Result := RegKeyExists(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{293636ED-DF86-493B-813B-33B03D8B4071}_is1');
end;

function HasRuntime(Root: Integer): Boolean;
var
  Version: String;
begin
  Result := RegQueryStringValue(Root,
    'Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}',
    'pv', Version) and (Version <> '') and (Version <> '0.0.0.0');
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and not HasRuntime(HKLM32) and not HasRuntime(HKCU) then
    SuppressibleMsgBox(CustomMessage('RuntimeMissing'), mbInformation, MB_OK, IDOK);
end;
