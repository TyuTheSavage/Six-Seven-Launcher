param()

$ErrorActionPreference = 'Stop'

$launcherRoot = $PSScriptRoot
$sourceRoot = Split-Path -Parent (Split-Path -Parent $launcherRoot)
$nvidiaRepo = Join-Path $sourceRoot 'larp'
$amdRepo = Join-Path $sourceRoot 'larp-amd'
$miniXsRepo = Join-Path $sourceRoot 'MiniXS'
$nvidiaCommit = 'f2d29fea48a920b608c2e750d25ebfe06e0288c2'
$amdCommit = '5abf5e339654a07935ed4b27d3a696c1d3f61f0c'
$nvidiaTag = 'v1.3.0'
$amdTag = 'amd-v1.3.0'
$buildRoot = Join-Path $env:TEMP 'SixSevenLauncherBuild\4.00'
$dxcRoot = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'

function Get-SourceMetadata([string]$Repo, [string]$Name, [string]$Commit) {
    if (-not (Test-Path -LiteralPath (Join-Path $Repo 'Cargo.toml'))) {
        throw "$Name source repository not found: $Repo"
    }
    return @{ Commit = $Commit }
}

function Find-Dxc {
    if (-not (Test-Path -LiteralPath $dxcRoot)) { throw "Windows SDK DXC folder not found: $dxcRoot" }
    $found = Get-ChildItem -LiteralPath $dxcRoot -Directory | Sort-Object Name -Descending |
        ForEach-Object { Join-Path $_.FullName 'x64\dxc.exe' } |
        Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    if (-not $found) { throw 'dxc.exe was not found in the installed Windows SDK.' }
    return $found
}

function Invoke-LarpBuild([string]$Name, [string]$Source, [string]$Commit, [string]$BuildTag) {
    $target = Join-Path $buildRoot ("target\{0}-{1}" -f $Name, $Commit)
    $env:CARGO_TARGET_DIR = $target
    $env:DXC = Find-Dxc
    $env:LARP_COMMIT = $Commit
    $env:LARP_BUILD = $BuildTag
    Write-Host "Compiling $Name LARP source into $target"
    & cargo build --offline --release --locked --manifest-path (Join-Path $Source 'Cargo.toml') -p larp
    if ($LASTEXITCODE -ne 0) { throw "$Name LARP source compilation failed." }
    $exe = Join-Path $target 'release\larp.exe'
    if (-not (Test-Path -LiteralPath $exe)) { throw "$Name build did not produce larp.exe." }
    return $exe
}

function Invoke-MiniXSBuild([string]$Source, [string]$Commit) {
    $target = Join-Path $env:TEMP ("SixSevenLauncherBuild\MiniXS-{0}" -f $Commit)
    $env:CARGO_TARGET_DIR = $target
    $env:RUSTUP_TOOLCHAIN = '1.98.1'
    $env:DXC = Find-Dxc
    $env:MINIXS_GIT_SHA = $Commit
    Write-Host "Compiling MiniXS $Commit into $target with Rust 1.98.1"
    & cargo build --offline --release --locked --manifest-path (Join-Path $Source 'Cargo.toml') --bin MiniXS
    if ($LASTEXITCODE -ne 0) { throw 'MiniXS source compilation failed.' }
    $env:RUSTUP_TOOLCHAIN = 'stable'
    $exe = Join-Path $target 'release\MiniXS.exe'
    if (-not (Test-Path -LiteralPath $exe)) { throw "MiniXS build did not produce MiniXS.exe: $exe" }
    return $exe
}

New-Item -ItemType Directory -Force -Path $buildRoot | Out-Null
$nvidia = Get-SourceMetadata $nvidiaRepo 'NVIDIA LARP' $nvidiaCommit
$amd = Get-SourceMetadata $amdRepo 'AMD LARP' $amdCommit
$miniXsCommit = (& git -c "safe.directory=$miniXsRepo" -C $miniXsRepo rev-parse --short=7 HEAD).Trim()
if ($LASTEXITCODE -ne 0 -or -not $miniXsCommit) { throw "Could not read the MiniXS Git revision: $miniXsRepo" }
Write-Host "NVIDIA source commit: $($nvidia.Commit)"
Write-Host "AMD source commit:    $($amd.Commit)"
Write-Host "MiniXS source commit:  $miniXsCommit"

$installedToolchains = & rustup toolchain list
if ($LASTEXITCODE -ne 0 -or -not ($installedToolchains -match '(^|\s)stable(-|\s|$)')) {
    throw 'The stable Rust toolchain must already be installed for this offline build.'
}
if (-not ($installedToolchains -match '(^|\s)1\.98\.1(-|\s|$)')) {
    throw 'The Rust 1.98.1 toolchain required by MiniXS must already be installed for this offline build.'
}
$env:RUSTUP_TOOLCHAIN = 'stable'
$nvidiaExe = Invoke-LarpBuild 'nvidia' $nvidiaRepo $nvidia.Commit $nvidiaTag
$amdExe = Invoke-LarpBuild 'amd' $amdRepo $amd.Commit $amdTag
$miniXsExe = Invoke-MiniXSBuild $miniXsRepo $miniXsCommit

$offlineRuntimeSource = Join-Path $launcherRoot '..\Launcher-Linux\runtime\larp\bin'
$offlineRuntime = Join-Path $launcherRoot 'offline-runtime'
foreach ($required in @('D3D12\D3D12Core.dll', 'D3D12\d3d12SDKLayers.dll', 'fsr\amd_fidelityfx_loader_dx12.dll', 'fsr\amd_fidelityfx_upscaler_dx12.dll', 'fsr\amd_fidelityfx_framegeneration_dx12.dll', 'shader-replace')) {
    if (-not (Test-Path -LiteralPath (Join-Path $offlineRuntimeSource $required))) {
        throw "Offline runtime source is missing ${required}: $offlineRuntimeSource"
    }
}
$offlineRuntimeNvidia = Join-Path $offlineRuntime 'nvidia\bin'
$offlineRuntimeAmd = Join-Path $offlineRuntime 'amd\bin'
$offlineRuntimeMiniXS = Join-Path $offlineRuntime 'minixs\bin'
$savedSdl = Join-Path $buildRoot 'assets\SDL3.dll'
$savedMfg = Join-Path $buildRoot 'assets\MiniXS\mfg\MFGUnlocker.dll'
$oldSdl = Join-Path $offlineRuntimeNvidia 'SDL3.dll'
$oldMfg = Join-Path $offlineRuntimeMiniXS 'mfg\MFGUnlocker.dll'
if (Test-Path -LiteralPath $oldSdl) {
    New-Item -ItemType Directory -Force -Path (Split-Path $savedSdl -Parent) | Out-Null
    Copy-Item -LiteralPath $oldSdl -Destination $savedSdl -Force
}
if (-not (Test-Path -LiteralPath $oldMfg -PathType Leaf)) {
    throw "Offline MiniXS runtime is missing its bundled MFG Unlocker: $oldMfg"
}
New-Item -ItemType Directory -Force -Path (Split-Path $savedMfg -Parent) | Out-Null
Copy-Item -LiteralPath $oldMfg -Destination $savedMfg -Force
if (Test-Path -LiteralPath $offlineRuntime) { Remove-Item -LiteralPath $offlineRuntime -Recurse -Force }
New-Item -ItemType Directory -Force -Path $offlineRuntimeNvidia, $offlineRuntimeAmd, $offlineRuntimeMiniXS | Out-Null
foreach ($destination in @($offlineRuntimeNvidia, $offlineRuntimeAmd, $offlineRuntimeMiniXS)) {
    foreach ($folder in @('D3D12', 'fsr')) {
        Copy-Item -LiteralPath (Join-Path $offlineRuntimeSource $folder) -Destination $destination -Recurse -Force
    }
    if (Test-Path -LiteralPath $savedSdl) {
        Copy-Item -LiteralPath $savedSdl -Destination (Join-Path $destination 'SDL3.dll') -Force
    }
}
foreach ($entry in @(@{ Name = 'nvidia'; Tag = $nvidiaTag; Commit = $nvidia.Commit; Bin = $offlineRuntimeNvidia }, @{ Name = 'amd'; Tag = $amdTag; Commit = $amd.Commit; Bin = $offlineRuntimeAmd }, @{ Name = 'minixs'; Tag = "MiniXS-$miniXsCommit"; Commit = $miniXsCommit; Bin = $offlineRuntimeMiniXS })) {
    $shaderSource = Join-Path $offlineRuntimeSource 'shader-replace'
    if (-not (Get-ChildItem -LiteralPath $shaderSource -Filter '*.dxil' -Recurse -File -ErrorAction SilentlyContinue | Select-Object -First 1)) {
        throw "Offline runtime bundle has no compiled shader replacements: $shaderSource"
    }
    Copy-Item -LiteralPath $shaderSource -Destination $entry.Bin -Recurse -Force
    $manifest = "Six-Seven Launcher offline runtime`n$($entry.Name): $($entry.Tag) ($($entry.Commit))`n"
    [System.IO.File]::WriteAllText((Join-Path (Split-Path $entry.Bin -Parent) 'manifest.txt'), $manifest, [System.Text.UTF8Encoding]::new($false))
}
$mfgBundle = Join-Path $offlineRuntimeMiniXS 'mfg'
New-Item -ItemType Directory -Force -Path $mfgBundle | Out-Null
Copy-Item -LiteralPath $savedMfg -Destination (Join-Path $mfgBundle 'MFGUnlocker.dll') -Force
$streamlineSource = Join-Path $launcherRoot '..\.DLSS\Streamline'
$requiredStreamline = @('sl.interposer.dll', 'sl.common.dll', 'sl.dlss.dll', 'sl.dlss_g.dll', 'sl.reflex.dll', 'sl.pcl.dll', 'nvngx_dlss.dll', 'nvngx_dlssg.dll')
foreach ($file in $requiredStreamline) {
    if (-not (Test-Path -LiteralPath (Join-Path $streamlineSource "bin\x64\$file"))) {
        throw "MiniXS NVIDIA runtime dependency is missing: $streamlineSource\bin\x64\$file"
    }
}
foreach ($destination in @($offlineRuntimeNvidia, $offlineRuntimeMiniXS)) {
    Copy-Item -LiteralPath $streamlineSource -Destination (Join-Path $destination 'streamline') -Recurse -Force
    $dlssRuntime = Join-Path $destination 'dlss'
    New-Item -ItemType Directory -Force -Path $dlssRuntime | Out-Null
    foreach ($file in @('nvngx_dlss.dll', 'nvngx_dlssg.dll')) {
        Copy-Item -LiteralPath (Join-Path $streamlineSource "bin\x64\$file") -Destination $dlssRuntime -Force
    }
}

$env:SIXSEVEN_NVIDIA_BIN = $nvidiaExe
$env:SIXSEVEN_AMD_BIN = $amdExe
$env:SIXSEVEN_NVIDIA_TAG = $nvidiaTag
$env:SIXSEVEN_AMD_TAG = $amdTag
$env:SIXSEVEN_MINIXS_BIN = $miniXsExe
$env:SIXSEVEN_MINIXS_TAG = "MiniXS-$miniXsCommit"
$env:CARGO_TARGET_DIR = Join-Path $buildRoot 'target\launcher'
Write-Host 'Compiling the Six-Seven Launcher GUI and embedding the source-built LARP, LARP-AMD, and MiniXS runtimes.'
& cargo build --offline --release --locked --manifest-path (Join-Path $launcherRoot 'Cargo.toml')
if ($LASTEXITCODE -ne 0) { throw 'Six-Seven Launcher compilation failed.' }

$builtLauncher = Join-Path $env:CARGO_TARGET_DIR 'release\six-seven-launcher.exe'
$destination = Join-Path $launcherRoot 'Six-Seven Launcher.exe'
if (-not (Test-Path -LiteralPath $builtLauncher)) { throw "Launcher output not found: $builtLauncher" }
Copy-Item -LiteralPath $builtLauncher -Destination $destination -Force
Write-Host "Built: $destination"
Get-FileHash -LiteralPath $destination -Algorithm SHA256
