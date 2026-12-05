param([switch]$UsePrebuiltSources)
$ErrorActionPreference = 'Stop'

# Change this value for the next release.
$LauncherVersion = '3.23'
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

$larpRepo = Find-SourceRepo 'larp'
$miniRepo = Find-SourceRepo 'minivi'
$revicRepo = Find-SourceRepo 'revic3'
$larpTarget = Join-Path $buildDir 'larp-target'
$miniTarget = Join-Path $buildDir 'minivi-target'
$revicTarget = Join-Path $buildDir 'revic3-target'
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
New-Item -ItemType Directory -Force $larpDlss, $larpFsr, (Join-Path $larpOut 'shader-replace') | Out-Null
Copy-Item (Join-Path $root '.DLSS\Streamline\bin\x64\*') $larpDlss -Force
Copy-Item (Join-Path $root '.DLSS\Streamline\license.txt') $larpDlss -Force
foreach ($file in @('amd_fidelityfx_loader_dx12.dll', 'amd_fidelityfx_upscaler_dx12.dll', 'amd_fidelityfx_framegeneration_dx12.dll')) {
    Copy-Item (Join-Path $root ('.FSR4\' + $file)) $larpFsr -Force
}
Copy-Item (Join-Path $PSScriptRoot 'AMD-FidelityFX-SDK-LICENSE.md') (Join-Path $larpFsr 'LICENSE.md') -Force

$zipPath = Join-Path $buildDir 'payload.zip'
Remove-Item -LiteralPath $zipPath -Force -ErrorAction SilentlyContinue
Add-Type -AssemblyName System.IO.Compression.FileSystem
[IO.Compression.ZipFile]::CreateFromDirectory($payload, $zipPath, [IO.Compression.CompressionLevel]::Optimal, $false)

$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
if (-not (Test-Path -LiteralPath $csc)) { throw "C# compiler not found: $csc" }
$chooser = Join-Path $PSScriptRoot 'SixSevenLauncher.cs'
Copy-Item (Join-Path $PSScriptRoot 'Program.cs') $chooser -Force
$source = [IO.File]::ReadAllText($chooser)
$source = $source.Replace('__LAUNCHER_VERSION4__', $LauncherVersion4).Replace('__LAUNCHER_VERSION__', $LauncherVersion)
[IO.File]::WriteAllText($chooser, $source, [Text.UTF8Encoding]::new($false))
try {
    $exe = Join-Path $PSScriptRoot 'Six-Seven Launcher.exe'
    & $csc -nologo -target:winexe -platform:x64 -optimize+ ("-out:" + $exe) ("-win32icon:" + (Join-Path $PSScriptRoot 'icon.ico')) `
        -r:System.dll -r:System.Drawing.dll -r:System.Windows.Forms.dll `
        -r:System.IO.Compression.dll -r:System.IO.Compression.FileSystem.dll `
        ("-resource:" + $zipPath + ',SixSeven.Payload.zip') $chooser
    if ($LASTEXITCODE -ne 0) { throw 'Six-Seven Launcher compilation failed.' }
} finally { Remove-Item -LiteralPath $chooser -Force -ErrorAction SilentlyContinue }
Get-Item $exe | Select-Object FullName, Length
Get-FileHash $exe -Algorithm SHA256 | Select-Object Hash
