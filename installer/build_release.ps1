# Script completo de build Release, pacote MSIX assinado (1º nível Win11) e instalador Inno Setup (.exe)
$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

Write-Host "=== 1. Compilando pdf2img.exe e pdf2img_shell.dll em modo Release ===" -ForegroundColor Cyan
cargo build --release --workspace
if ($LASTEXITCODE -ne 0) { throw "Falha ao compilar projeto Rust" }

$StageDir = Join-Path $Root "dist\stage"
New-Item -ItemType Directory -Force -Path $StageDir | Out-Null

Write-Host "=== 2. Copiando binários e bibliotecas nativas para dist\stage ===" -ForegroundColor Cyan
Copy-Item "target\release\pdf2img.exe" "$StageDir\pdf2img.exe" -Force
Copy-Item "target\release\pdf2img_shell.dll" "$StageDir\pdf2img_shell.dll" -Force
Copy-Item "third_party\bin\pdfium.dll" "$StageDir\pdfium.dll" -Force
Copy-Item "third_party\bin\openjp2.dll" "$StageDir\openjp2.dll" -Force

$OpjBin = "third_party\openjpeg\openjpeg-v2.5.4-windows-x64\bin"
foreach ($dll in @("vcruntime140.dll", "vcruntime140_1.dll", "msvcp140.dll")) {
    Copy-Item (Join-Path $OpjBin $dll) (Join-Path $StageDir $dll) -Force
}

Write-Host "=== 3. Gerando e assinando pacote Sparse MSIX (Menu 1º nível Windows 11) ===" -ForegroundColor Cyan
$MakeAppx = (Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin\*\x64\makeappx.exe" | Sort-Object FullName -Descending | Select-Object -First 1).FullName
$SignTool = (Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin\*\x64\signtool.exe" | Sort-Object FullName -Descending | Select-Object -First 1).FullName

if (-not $MakeAppx -or -not $SignTool) {
    throw "Windows SDK (makeappx.exe / signtool.exe) não encontrado."
}

$MsixOut = Join-Path $StageDir "pdf2img_shell.msix"
if (Test-Path $MsixOut) { Remove-Item $MsixOut -Force }

& $MakeAppx pack /d (Join-Path $Root "msix") /p $MsixOut /nv /o
if ($LASTEXITCODE -ne 0) { throw "Falha ao empacotar MSIX com makeappx.exe" }

# Reutiliza ou cria certificado de assinatura de código autoassinado para CN=Marcio Guimaraes
$CertDir = Join-Path $Root "dist\cert"
New-Item -ItemType Directory -Force -Path $CertDir | Out-Null
$PfxPath = Join-Path $CertDir "pdf2img_signing.pfx"
$CerPath = Join-Path $StageDir "pdf2img_cert.cer"
$PfxPass = ConvertTo-SecureString -String "pdf2img-local-sign-2026" -Force -AsPlainText

$ExistingCert = Get-ChildItem Cert:\CurrentUser\My | Where-Object {
    $_.Subject -eq "CN=Marcio Guimaraes" -and $_.FriendlyName -eq "pdf2img Shell Signing Certificate"
} | Select-Object -First 1

if (-not $ExistingCert) {
    $ExistingCert = New-SelfSignedCertificate `
        -Type CodeSigningCert `
        -Subject "CN=Marcio Guimaraes" `
        -FriendlyName "pdf2img Shell Signing Certificate" `
        -KeyAlgorithm RSA `
        -KeyLength 2048 `
        -HashAlgorithm SHA256 `
        -Provider "Microsoft Enhanced RSA and AES Cryptographic Provider" `
        -KeyExportPolicy Exportable `
        -CertStoreLocation "Cert:\CurrentUser\My" `
        -NotAfter (Get-Date).AddYears(10)
}

Export-PfxCertificate -Cert $ExistingCert -FilePath $PfxPath -Password $PfxPass | Out-Null
Export-Certificate -Cert $ExistingCert -FilePath $CerPath | Out-Null

& $SignTool sign /fd SHA256 /f $PfxPath /p "pdf2img-local-sign-2026" $MsixOut
if ($LASTEXITCODE -ne 0) { throw "Falha ao assinar pdf2img_shell.msix com signtool.exe" }

Write-Host "=== 4. Compilando instalador Inno Setup (.exe) ===" -ForegroundColor Cyan
$Iscc = @(
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
    "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
    "C:\Program Files\Inno Setup 6\ISCC.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1

if (-not $Iscc) {
    throw "Inno Setup 6 (ISCC.exe) não encontrado."
}

& $Iscc (Join-Path $Root "installer\pdf2img.iss")
if ($LASTEXITCODE -ne 0) { throw "Falha ao compilar instalador com ISCC.exe" }

Write-Host "=== CONCLUÍDO! ===" -ForegroundColor Green
Get-ChildItem (Join-Path $Root "dist") -File | Select-Object Name, @{Name="MB";Expression={[math]::Round($_.Length/1MB, 2)}}
