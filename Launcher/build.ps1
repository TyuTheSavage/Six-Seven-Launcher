param([switch]$UsePrebuiltSources, [switch]$OutputInBuildDir)
$ErrorActionPreference = 'Stop'

# Change this value for the next release.
$LauncherVersion = '3.24'
if ($LauncherVersion -notmatch '^\d+\.\d+$') { throw "LauncherVersion must use major.minor format; got '$LauncherVersion'." }
$LauncherVersion4 = "$LauncherVersion.0.0"
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$buildDir = Join-Path $PSScriptRoot 'build'
$payload = Join-Path $buildDir 'payload-new'

function Find-SourceRepo([string]$name) {
    $matches = @(Get-ChildItem -LiteralPath $root -Directory -Filter ("b." + $name + '@*'))
    if ($matches.Count -ne 1) { throw "Expected one b.$name@<revision> source directory beside Launcher; found $($matches.Count)." }
    return $matches[0].FullName
}

function Get-LauncherBuildFile([string]$Url, [string]$Path) {
    if (Test-Path -LiteralPath $Path) { return }
    New-Item -ItemType Directory -Force (Split-Path $Path) | Out-Null
    $part = "$Path.part"
    $downloaded = $false
    if (Get-Command curl.exe -ErrorAction SilentlyContinue) {
        & curl.exe --location --fail --silent --show-error --output $part $Url
        $downloaded = ($LASTEXITCODE -eq 0)
    }
    if (-not $downloaded) {
        Remove-Item -LiteralPath $part -Force -ErrorAction SilentlyContinue
        $python = Get-Command python.exe -ErrorAction SilentlyContinue
        if (-not $python) { throw "Could not download $Url; install Python or a Windows curl with working HTTPS." }
        & $python.Source -c 'import urllib.request,sys; urllib.request.urlretrieve(sys.argv[1], sys.argv[2])' $Url $part
        if ($LASTEXITCODE -ne 0) { throw "Could not download $Url with Python either." }
    }
    Move-Item -LiteralPath $part -Destination $Path -Force
}

$larpRepo = Find-SourceRepo 'larp'
$miniRepo = Find-SourceRepo 'minivi'
$revicRepo = Find-SourceRepo 'revic3'
$larpTarget = Join-Path $buildDir 'larp-target'
$miniTarget = Join-Path $buildDir 'minivi-target'
$revicTarget = Join-Path $buildDir 'revic3-target'
$larpAgilityVersion = '1.620.2'
$larpAgilityPackage = Join-Path $buildDir "agility\microsoft.direct3d.d3d12.$larpAgilityVersion.nupkg"
$larpAgilityUrl = "https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.d3d12/$larpAgilityVersion/microsoft.direct3d.d3d12.$larpAgilityVersion.nupkg"
Get-LauncherBuildFile $larpAgilityUrl $larpAgilityPackage
$larpAgilityHash = (Get-FileHash -LiteralPath $larpAgilityPackage -Algorithm SHA512).Hash.ToLowerInvariant()
$expectedLarpAgilityHash = 'd683ff7f5726906c3f43d299f6cdd4b1cad22f8329ccd27b3492d0a1413d9904102b8d543419bec3b3545c86bf49f6a500ebf42d95c999aa0969e5d693032735'
if ($larpAgilityHash -ne $expectedLarpAgilityHash) { throw "D3D12 Agility 1.620.2 SHA-512 mismatch: $larpAgilityHash" }
New-Item -ItemType Directory -Force $buildDir | Out-Null

if (-not $UsePrebuiltSources) {
    $env:CARGO_TARGET_DIR = $larpTarget
    Push-Location $larpRepo
    try { cargo build --locked --release -p larp; if ($LASTEXITCODE -ne 0) { throw 'LARP source build failed.' } }
    finally { Pop-Location }

    $env:CARGO_TARGET_DIR = $miniTarget
    Push-Location $miniRepo
    try { cargo build --locked --release --bin MiniVI; if ($LASTEXITCODE -ne 0) { throw 'MiniVI source build failed.' } }
    finally { Pop-Location }

    $env:CARGO_TARGET_DIR = $revicTarget
    Push-Location $revicRepo
    try { cargo build --locked --release -p victory; if ($LASTEXITCODE -ne 0) { throw 'ReVIc source build failed.' } }
    finally { Pop-Location }
}

$artifacts = @(
    (Join-Path $larpTarget 'release\larp.exe'),
    (Join-Path $miniTarget 'release\MiniVI.exe'),
    (Join-Path $revicTarget 'release\victory.exe'),
    (Join-Path $root '.DLSS\Streamline\bin\x64\nvngx_dlss.dll'),
    (Join-Path $root '.FSR4\amd_fidelityfx_loader_dx12.dll')
)
foreach ($artifact in $artifacts) {
    if (-not (Test-Path -LiteralPath $artifact -PathType Leaf)) { throw "Missing required source build or runtime asset: $artifact" }
}

Remove-Item -LiteralPath $payload -Recurse -Force -ErrorAction SilentlyContinue
$larpOut = Join-Path $payload 'LARP'
$miniOut = Join-Path $payload 'MiniVI'
$revicOut = Join-Path $payload 'ReVIc'
New-Item -ItemType Directory -Force $larpOut, $miniOut, $revicOut | Out-Null
Copy-Item (Join-Path $larpTarget 'release\larp.exe') (Join-Path $larpOut 'larp.exe') -Force
Copy-Item (Join-Path $larpRepo 'LICENSE') (Join-Path $larpOut 'LICENSE.txt') -Force
Copy-Item (Join-Path $miniTarget 'release\MiniVI.exe') (Join-Path $miniOut 'MiniVI.exe') -Force
Copy-Item (Join-Path $miniRepo 'LICENSE') (Join-Path $miniOut 'LICENSE.txt') -Force
Copy-Item (Join-Path $revicTarget 'release\victory.exe') (Join-Path $revicOut 'victory.exe') -Force
Copy-Item (Join-Path $revicRepo 'LICENSE') (Join-Path $revicOut 'LICENSE.txt') -Force

# LARP's compiled source expects SDK runtimes by folder path. These project-level
# runtime files are bundled alongside the compiled LARP binary; source repos stay untouched.
$larpDlss = Join-Path $larpOut 'dlss'
$larpFsr = Join-Path $larpOut 'fsr'
$larpAgilityOut = Join-Path $larpOut 'D3D12'
New-Item -ItemType Directory -Force $larpDlss, $larpFsr, $larpAgilityOut, (Join-Path $larpOut 'shader-replace') | Out-Null
Copy-Item (Join-Path $root '.DLSS\Streamline\bin\x64\*') $larpDlss -Force
Copy-Item (Join-Path $root '.DLSS\Streamline\license.txt') $larpDlss -Force
foreach ($file in @('amd_fidelityfx_loader_dx12.dll', 'amd_fidelityfx_upscaler_dx12.dll', 'amd_fidelityfx_framegeneration_dx12.dll')) {
    Copy-Item (Join-Path $root ('.FSR4\' + $file)) $larpFsr -Force
}
Copy-Item (Join-Path $PSScriptRoot 'AMD-FidelityFX-SDK-LICENSE.md') (Join-Path $larpFsr 'LICENSE.md') -Force

# LARP exports SDK version 620 and requires the matching Agility 1.620.2
# redistributable beside larp.exe. Without it D3D12 returns INVALID_REDIST.
Add-Type -AssemblyName System.IO.Compression.FileSystem
$larpAgilityZip = [IO.Compression.ZipFile]::OpenRead($larpAgilityPackage)
try {
    foreach ($entryName in @('build/native/bin/x64/D3D12Core.dll', 'build/native/bin/x64/d3d12SDKLayers.dll')) {
        $entry = $larpAgilityZip.GetEntry($entryName)
        if (-not $entry) { throw "D3D12 Agility package is missing $entryName." }
        $destination = Join-Path $larpAgilityOut (Split-Path $entryName -Leaf)
        $input = $entry.Open()
        try {
            $output = [IO.File]::Open($destination, [IO.FileMode]::Create, [IO.FileAccess]::Write, [IO.FileShare]::None)
            try { $input.CopyTo($output) } finally { $output.Dispose() }
        } finally { $input.Dispose() }
    }
    $licenseEntry = $larpAgilityZip.Entries | Where-Object { $_.FullName -match '(^|/)(LICENSE|LICENSE\.TXT|THIRD-PARTY-NOTICES\.TXT)$' } | Select-Object -First 1
    if ($licenseEntry) {
        $input = $licenseEntry.Open()
        try {
            $output = [IO.File]::Open((Join-Path $larpAgilityOut 'LICENSE.txt'), [IO.FileMode]::Create, [IO.FileAccess]::Write, [IO.FileShare]::None)
            try { $input.CopyTo($output) } finally { $output.Dispose() }
        } finally { $input.Dispose() }
    }
} finally { $larpAgilityZip.Dispose() }
if (-not (Test-Path -LiteralPath (Join-Path $larpAgilityOut 'D3D12Core.dll'))) { throw 'LARP D3D12Core.dll did not stage.' }

$zipPath = Join-Path $buildDir 'payload.zip'
Remove-Item -LiteralPath $zipPath -Force -ErrorAction SilentlyContinue
[IO.Compression.ZipFile]::CreateFromDirectory($payload, $zipPath, [IO.Compression.CompressionLevel]::Optimal, $false)

$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
if (-not (Test-Path -LiteralPath $csc)) { throw "C# compiler not found: $csc" }
$chooser = Join-Path $buildDir 'SixSevenLauncher.generated.cs'
Copy-Item (Join-Path $PSScriptRoot 'Program.cs') $chooser -Force
$source = [IO.File]::ReadAllText($chooser)
$source = $source.Replace('__LAUNCHER_VERSION4__', $LauncherVersion4).Replace('__LAUNCHER_VERSION__', $LauncherVersion)
[IO.File]::WriteAllText($chooser, $source, [Text.UTF8Encoding]::new($false))
try {
    $exe = if ($OutputInBuildDir) { Join-Path $buildDir 'Six-Seven Launcher.exe' } else { Join-Path $PSScriptRoot 'Six-Seven Launcher.exe' }
    $compiledExe = Join-Path $buildDir 'Six-Seven Launcher.generated.exe'
    & $csc -nologo -target:winexe -platform:x64 -optimize+ ("-out:" + $compiledExe) ("-win32icon:" + (Join-Path $PSScriptRoot 'icon.ico')) `
        -r:System.dll -r:System.Drawing.dll -r:System.Windows.Forms.dll `
        -r:System.IO.Compression.dll -r:System.IO.Compression.FileSystem.dll `
        ("-resource:" + $zipPath + ',SixSeven.Payload.zip') $chooser
    if ($LASTEXITCODE -ne 0) { throw 'Six-Seven Launcher compilation failed.' }
    if ($OutputInBuildDir) { Move-Item -LiteralPath $compiledExe -Destination $exe -Force }
    else { Copy-Item -LiteralPath $compiledExe -Destination $exe -Force }
} finally {
    Remove-Item -LiteralPath $chooser, $compiledExe -Force -ErrorAction SilentlyContinue
}
Get-Item $exe | Select-Object FullName, Length
Get-FileHash $exe -Algorithm SHA256 | Select-Object Hash
