# Validate exactly the Windows files named by the packaging step.
param(
    [Parameter(Mandatory)][string]$Folder,
    [Parameter(Mandatory)][string]$Version,
    [switch]$Installer,
    [switch]$Signed
)
$ErrorActionPreference = 'Stop'
$names = if ($Installer) { "GL1F0-$Version-setup-x64.exe" } else {
    'GL1F0-Studio.exe', 'glifo-create.exe', 'glifo-mcp.exe'
}
foreach ($name in $names) {
    $path = Join-Path $Folder $name
    $info = (Get-Item -LiteralPath $path).VersionInfo
    # Inno Setup pads strings in its version resource.
    if ($info.ProductName.TrimEnd() -cne 'GL1F0 Studio' -or
        $info.ProductVersion.TrimEnd() -cne $Version -or
        $info.OriginalFilename.TrimEnd() -cne $name) {
        throw "Unexpected Windows product, version or file name in $path"
    }
    if ($Signed) {
        $signature = Get-AuthenticodeSignature -LiteralPath $path
        if ($signature.Status -ne 'Valid' -or !$signature.TimeStamperCertificate -or
            $signature.SignerCertificate.GetNameInfo('SimpleName', $false) -cne 'SignPath Foundation') {
            throw "Expected a valid, timestamped SignPath Foundation signature on $name"
        }
    }
}
