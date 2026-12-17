param(
    [Parameter(Mandatory=$true)]
    [string]$AppDir
)

$ErrorActionPreference = "SilentlyContinue"

Get-AppxPackage -Name "MarcioGuimaraes.pdf2img" | Remove-AppxPackage -ErrorAction SilentlyContinue

$certPath = Join-Path $AppDir "pdf2img_cert.cer"
if (Test-Path $certPath) {
    $cert = New-Object System.Security.Cryptography.X509Certificates.X509Certificate2($certPath)
    $thumb = $cert.Thumbprint
    foreach ($storeName in @("TrustedPeople", "Root")) {
        $store = New-Object System.Security.Cryptography.X509Certificates.X509Store($storeName, "LocalMachine")
        $store.Open("ReadWrite")
        try {
            $matches = $store.Certificates | Where-Object { $_.Thumbprint -eq $thumb }
            foreach ($m in $matches) {
                $store.Remove($m)
            }
        } finally {
            $store.Close()
        }
    }
}
