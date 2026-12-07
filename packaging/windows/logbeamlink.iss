; Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
; © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
; Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
; LogBeamLink for Windows: the installer (Inno Setup 6). It installs for the user who runs it, with no
; administrator rights, in %LOCALAPPDATA%\Programs\LogBeamLink; the Start menu shortcut carries the program's
; AppUserModelID, so its notifications show under its name. At the end, the network test (once per computer). The
; settings, the history, the recordings and the network test's result stay when the program is removed.
; Usage: iscc /DVersao=1.0.0 /DVersaoNum=1.0.0.0 /DPasta=..\..\dist\LogBeamLink logbeamlink.iss

#ifndef Versao
  #define Versao "0.0.0"
#endif
#ifndef VersaoNum
  #define VersaoNum "0.0.0.0"
#endif
#ifndef Pasta
  #define Pasta "..\..\dist\LogBeamLink"
#endif
#ifndef Saida
  #define Saida "..\..\dist"
#endif

[Setup]
AppId={{66F009CA-E627-4580-BFCB-62E41D2476DA}
AppName=LogBeamLink
AppVersion={#Versao}
AppVerName=LogBeamLink {#Versao}
AppPublisher=Octávio Filipe Pereira Gonçalves CT7BFV
AppPublisherURL=https://logbeam.org/logbeamlink/
AppSupportURL=https://logbeam.org/logbeamlink/
AppUpdatesURL=https://logbeam.org/logbeamlink/
AppCopyright=© 2026 Octávio Filipe Pereira Gonçalves CT7BFV · GPL-3.0-or-later
VersionInfoVersion={#VersaoNum}
DefaultDirName={autopf}\LogBeamLink
DefaultGroupName=LogBeamLink
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir={#Saida}
OutputBaseFilename=LogBeamLink-Setup-{#Versao}
SetupIconFile=logbeamlink.ico
UninstallDisplayIcon={app}\bin\logbeamlink.exe
UninstallDisplayName=LogBeamLink
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ShowLanguageDialog=auto
CloseApplications=yes

[Languages]
Name: "pt"; MessagesFile: "compiler:Languages\Portuguese.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[InstallDelete]
; a new version replaces the program folder whole (no DLL of an older GTK stays behind)
Type: filesandordirs; Name: "{app}\bin"
Type: filesandordirs; Name: "{app}\lib"
Type: filesandordirs; Name: "{app}\share"

[Files]
Source: "{#Pasta}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\LogBeamLink"; Filename: "{app}\bin\logbeamlink.exe"; WorkingDir: "{app}\bin"; AppUserModelID: "org.logbeam.LogBeamLink"
Name: "{autodesktop}\LogBeamLink"; Filename: "{app}\bin\logbeamlink.exe"; WorkingDir: "{app}\bin"; AppUserModelID: "org.logbeam.LogBeamLink"; Tasks: desktopicon

[CustomMessages]
pt.TesteRede=A testar a ligação à rede EchoLink (portas UDP 5198 e 5199)...
en.TesteRede=Testing the connection to the EchoLink network (UDP ports 5198 and 5199)...
es.TesteRede=Probando la conexión a la red EchoLink (puertos UDP 5198 y 5199)...
fr.TesteRede=Test de la connexion au réseau EchoLink (ports UDP 5198 et 5199)...

[Run]
; the network test (UDP 5198 and 5199 from the EchoLink server), also in a silent installation; once per computer
; (an update doesn't repeat it), kept for the user in %LOCALAPPDATA%\logbeamlink\teste-rede and applied when the
; program opens. It never makes the installation fail.
Filename: "{app}\bin\logbeamlink.exe"; Parameters: "--teste-rede=instalacao"; StatusMsg: "{cm:TesteRede}"; Flags: runhidden waituntilterminated
Filename: "{app}\bin\logbeamlink.exe"; Description: "{cm:LaunchProgram,LogBeamLink}"; Flags: nowait postinstall skipifsilent
