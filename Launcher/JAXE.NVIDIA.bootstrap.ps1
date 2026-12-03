$ErrorActionPreference = 'Stop'
$base = $PSScriptRoot
$revision = (Get-Content -LiteralPath (Join-Path $base 'revision.txt') -Raw).Trim()
if ($revision -notmatch '^[A-Za-z0-9._-]+$') { throw 'The packaged JAXE NVIDIA revision name is invalid.' }
$destination = Join-Path $base $revision
$marker = Join-Path $destination '.sixseven-ready'
if (-not (Test-Path -LiteralPath $marker)) {
    $staging = Join-Path $base ($revision + '.extracting')
    if (Test-Path -LiteralPath $staging) { Remove-Item -LiteralPath $staging -Recurse -Force }
    New-Item -ItemType Directory -Force $staging | Out-Null
    Expand-Archive -LiteralPath (Join-Path $base 'package.zip') -DestinationPath $staging -Force
    Set-Content -LiteralPath (Join-Path $staging '.sixseven-ready') -Value $revision -Encoding ASCII
    if (Test-Path -LiteralPath $destination) { Remove-Item -LiteralPath $destination -Recurse -Force }
    Move-Item -LiteralPath $staging -Destination $destination
}
$powershell = Join-Path $env:WINDIR 'System32\WindowsPowerShell\v1.0\powershell.exe'
$arguments = '-NoLogo -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -STA -File "' + (Join-Path $destination 'jaxe.ps1') + '"'
Start-Process -FilePath $powershell -ArgumentList $arguments -WorkingDirectory $destination -WindowStyle Hidden
