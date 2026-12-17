param(
    [Parameter(Mandatory=$true)]
    [string]$CertPath
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path $CertPath)) {
    exit 0
}

$cert = New-Object System.Security.Cryptography.X509Certificates.X509Certificate2($CertPath)
$thumb = $cert.Thumbprint

foreach ($storeName in @("TrustedPeople", "Root")) {
    $store = New-Object System.Security.Cryptography.X509Certificates.X509Store($storeName, "LocalMachine")
    $store.Open("ReadWrite")
    try {
        $existing = $store.Certificates | Where-Object { $_.Thumbprint -eq $thumb }
        if (-not $existing) {
            $store.Add($cert)
        }
    } finally {
        $store.Close()
    }
}
