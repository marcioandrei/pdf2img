; Instalador Inno Setup 6 para pdf2img
; Copyright (c) 2026 Márcio Guimarães

#define MyAppName "pdf2img"
#define MyAppVersion "1.0.0"
#define MyAppPublisher "Márcio Guimarães"
#define MyAppCopyright "© 2026 Márcio Guimarães"
#define MyAppExeName "pdf2img.exe"

[Setup]
AppId={{4A2B7E91-9D33-4F2C-B812-2C9E6F3A7104}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion} — {#MyAppPublisher}
AppPublisher={#MyAppPublisher}
AppCopyright={#MyAppCopyright}
VersionInfoVersion=1.0.0.0
VersionInfoCompany={#MyAppPublisher}
VersionInfoCopyright={#MyAppCopyright}
VersionInfoDescription=Instalador do pdf2img — Visualizador, exportador de páginas e extrator de imagens PDF
VersionInfoProductName={#MyAppName}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
OutputDir=..\dist
OutputBaseFilename=pdf2img-{#MyAppVersion}-setup
SetupIconFile=..\assets\pdf2img.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName} ({#MyAppPublisher})
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=admin
ChangesAssociations=yes

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "win11menu"; Description: "Integrar ao menu de contexto de 1º nível do Windows 11 (botão direito em arquivos PDF)"; GroupDescription: "Integração com o Windows Explorer:"
Name: "classicmenu"; Description: "Integrar ao menu de contexto clássico (""Mostrar mais opções"" / Windows 10)"; GroupDescription: "Integração com o Windows Explorer:"
Name: "openwith"; Description: "Registrar pdf2img em ""Abrir com"" para arquivos PDF"; GroupDescription: "Integração com o Windows Explorer:"
Name: "desktopicon"; Description: "Criar atalho na Área de Trabalho"; GroupDescription: "Atalhos:"; Flags: unchecked

[Files]
Source: "..\dist\stage\pdf2img.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\stage\pdf2img_shell.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\stage\pdf2img_shell.msix"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\stage\pdf2img_cert.cer"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\stage\pdfium.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\stage\openjp2.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\stage\vcruntime140.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\stage\vcruntime140_1.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\stage\msvcp140.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "register_cert.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "register_shell.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "unregister_shell.ps1"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Comment: "pdf2img — {#MyAppPublisher}"
Name: "{group}\Desinstalar {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon; Comment: "pdf2img — {#MyAppPublisher}"

[Registry]
; Menu de contexto clássico (botão direito em .pdf -> Exportar páginas / Extrair imagens)
Root: HKLM; Subkey: "Software\Classes\SystemFileAssociations\.pdf\shell\pdf2img_export"; ValueType: string; ValueName: ""; ValueData: "pdf2img: Exportar páginas para JPG"; Flags: uninsdeletekey; Tasks: classicmenu
Root: HKLM; Subkey: "Software\Classes\SystemFileAssociations\.pdf\shell\pdf2img_export"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: classicmenu
Root: HKLM; Subkey: "Software\Classes\SystemFileAssociations\.pdf\shell\pdf2img_export\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" --export-pages --format jpg -- ""%1"""; Tasks: classicmenu

Root: HKLM; Subkey: "Software\Classes\SystemFileAssociations\.pdf\shell\pdf2img_extract"; ValueType: string; ValueName: ""; ValueData: "pdf2img: Extrair imagens para JPG"; Flags: uninsdeletekey; Tasks: classicmenu
Root: HKLM; Subkey: "Software\Classes\SystemFileAssociations\.pdf\shell\pdf2img_extract"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: classicmenu
Root: HKLM; Subkey: "Software\Classes\SystemFileAssociations\.pdf\shell\pdf2img_extract\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" --extract-images --format jpg -- ""%1"""; Tasks: classicmenu

; Registrar em "Abrir com" para arquivos .pdf
Root: HKLM; Subkey: "Software\Classes\Applications\{#MyAppExeName}"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "pdf2img — {#MyAppPublisher}"; Flags: uninsdeletekey; Tasks: openwith
Root: HKLM; Subkey: "Software\Classes\Applications\{#MyAppExeName}\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"",0"; Tasks: openwith
Root: HKLM; Subkey: "Software\Classes\Applications\{#MyAppExeName}\SupportedTypes"; ValueType: string; ValueName: ".pdf"; ValueData: ""; Tasks: openwith
Root: HKLM; Subkey: "Software\Classes\Applications\{#MyAppExeName}\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: openwith
Root: HKLM; Subkey: "Software\Classes\.pdf\OpenWithList\{#MyAppExeName}"; ValueType: string; ValueName: ""; ValueData: ""; Flags: uninsdeletekey; Tasks: openwith

[Run]
; 1. Instalar certificado confiável (como admin) para o pacote MSIX do menu de 1º nível do Windows 11
Filename: "powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -File ""{app}\register_cert.ps1"" -CertPath ""{app}\pdf2img_cert.cer"""; Flags: runhidden waituntilterminated; Tasks: win11menu; StatusMsg: "Configurando certificado da extensão do Windows 11..."
; 2. Registrar pacote Sparse MSIX no usuário atual para menu de contexto de 1º nível
Filename: "powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -File ""{app}\register_shell.ps1"" -AppDir ""{app}"""; Flags: runasoriginaluser runhidden waituntilterminated; Tasks: win11menu; StatusMsg: "Registrando menu de contexto de 1º nível do Windows 11..."
; 3. Opcional: abrir o pdf2img ao concluir
Filename: "{app}\{#MyAppExeName}"; Description: "Abrir o {#MyAppName}"; Flags: nowait postinstall skipifsilent runasoriginaluser

[UninstallRun]
Filename: "powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -File ""{app}\unregister_shell.ps1"" -AppDir ""{app}"""; Flags: runhidden waituntilterminated; RunOnceId: "UnregisterPdf2ImgShell"
