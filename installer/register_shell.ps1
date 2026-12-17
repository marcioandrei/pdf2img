param(
    [Parameter(Mandatory=$true)]
    [string]$AppDir
)

$ErrorActionPreference = "SilentlyContinue"

$build = [System.Environment]::OSVersion.Version.Build
if ($build -lt 22000) {
    exit 0
}

$msixPath = Join-Path $AppDir "pdf2img_shell.msix"
if (-not (Test-Path $msixPath)) {
    exit 0
}

Get-AppxPackage -Name "MarcioGuimaraes.pdf2img" | Remove-AppxPackage -ErrorAction SilentlyContinue
Add-AppxPackage -Path $msixPath -ExternalLocation $AppDir -ForceApplicationShutdown
