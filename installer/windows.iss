#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

[Setup]
AppId=ValorIdleHub
AppName=Valor Idle Hub
AppVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\Valor Idle Hub
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputBaseFilename=ValorIdleHub-Setup
Compression=lzma2
WizardStyle=modern

[Languages]
Name: "ptbr"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Files]
Source: "{#BuildDir}\valor-idle-hub.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#BuildDir}\WebView2Loader.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Bootstrapper}"; DestName: "WebView2Setup.exe"; Flags: dontcopy

[Icons]
Name: "{userprograms}\Valor Idle Hub"; Filename: "{app}\valor-idle-hub.exe"

[Run]
Filename: "{app}\valor-idle-hub.exe"; Description: "Abrir Valor Idle Hub"; Flags: nowait postinstall skipifsilent

[Code]
const
  RuntimeKey = 'Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';

function HasRuntimeAt(Root: Integer): Boolean;
var
  Version: String;
begin
  Result := RegQueryStringValue(Root, RuntimeKey, 'pv', Version) and
    (Version <> '') and (Version <> '0.0.0.0');
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  ExitCode: Integer;
begin
  Result := '';
  if HasRuntimeAt(HKLM32) or HasRuntimeAt(HKCU32) or HasRuntimeAt(HKCU64) then
    Exit;

  ExtractTemporaryFile('WebView2Setup.exe');
  if not Exec(ExpandConstant('{tmp}\WebView2Setup.exe'), '/silent /install',
    '', SW_HIDE, ewWaitUntilTerminated, ExitCode) then
    Result := 'Não foi possível iniciar o instalador do WebView2.'
  else if ExitCode <> 0 then
    Result := Format('Falha ao instalar o WebView2 (código %d). Verifique a conexão e tente novamente.', [ExitCode]);
end;
