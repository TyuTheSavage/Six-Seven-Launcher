param()

$ErrorActionPreference = 'Stop'

$launcherRoot = $PSScriptRoot
$gitRoot = Split-Path -Parent (Split-Path -Parent $launcherRoot)
$nvidiaRepo = Join-Path $gitRoot 'larp'
$amdRepo = Join-Path $gitRoot 'larp-amd'
$nvidiaCommit = 'f2d29fea48a920b608c2e750d25ebfe06e0288c2'
$amdCommit = '5abf5e339654a07935ed4b27d3a696c1d3f61f0c'
$nvidiaTag = 'v1.3.0'
$amdTag = 'amd-v1.3.0'
$buildRoot = Join-Path $env:TEMP 'SixSevenLauncherBuild\4.00'
$dxcRoot = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'

function Get-SourceCommit([string]$Repo, [string]$Name, [string]$Commit) {
    if (-not (Test-Path -LiteralPath (Join-Path $Repo 'Cargo.toml'))) {
        throw "$Name source repository not found: $Repo"
    }
    $resolved = (& git -c "safe.directory=$Repo" -C $Repo rev-parse --verify "$Commit^{commit}" 2>$null | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $resolved -notmatch '^[0-9a-fA-F]{40}$') {
        throw "Could not resolve $Name commit $Commit. Fetch it into $Repo and retry."
    }
    if ($resolved -ne $Commit) { throw "$Name commit resolved to $resolved, expected $Commit." }
    return @{ Commit = $resolved }
}

function Expand-SourceCommit([string]$Repo, [string]$Name, [string]$Commit) {
    $destination = Join-Path $buildRoot ("source\{0}-{1}" -f $Name, $Commit)
    $marker = Join-Path $destination '.sixseven-source-commit'
    if ((Test-Path -LiteralPath $marker) -and ((Get-Content -Raw -LiteralPath $marker).Trim() -eq $Commit)) {
        return $destination
    }

    New-Item -ItemType Directory -Force -Path $destination | Out-Null
    $archive = Join-Path $buildRoot ("{0}-{1}.tar" -f $Name, $Commit)
    & git -c "safe.directory=$Repo" -C $Repo archive --format=tar --output=$archive $Commit
    if ($LASTEXITCODE -ne 0) { throw "Could not archive $Name source at $Commit." }
    & tar -xf $archive -C $destination
    if ($LASTEXITCODE -ne 0) { throw "Could not stage $Name source at $destination." }
    [System.IO.File]::WriteAllText($marker, $Commit, [System.Text.UTF8Encoding]::new($false))
    return $destination
}

function Find-Dxc {
    if (-not (Test-Path -LiteralPath $dxcRoot)) { throw "Windows SDK DXC folder not found: $dxcRoot" }
    $found = Get-ChildItem -LiteralPath $dxcRoot -Directory | Sort-Object Name -Descending |
        ForEach-Object { Join-Path $_.FullName 'x64\dxc.exe' } |
        Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    if (-not $found) { throw 'dxc.exe was not found in the installed Windows SDK.' }
    return $found
}

function Invoke-LarpBuild([string]$Name, [string]$Source, [string]$Commit) {
    $target = Join-Path $buildRoot ("target\{0}-{1}" -f $Name, $Commit)
    $env:CARGO_TARGET_DIR = $target
    $env:DXC = Find-Dxc
    Write-Host "Compiling $Name LARP source into $target"
    & cargo build --release --locked --manifest-path (Join-Path $Source 'Cargo.toml') -p larp
    if ($LASTEXITCODE -ne 0) { throw "$Name LARP source compilation failed." }
    $exe = Join-Path $target 'release\larp.exe'
    if (-not (Test-Path -LiteralPath $exe)) { throw "$Name build did not produce larp.exe." }
    return $exe
}

New-Item -ItemType Directory -Force -Path $buildRoot | Out-Null
$nvidia = Get-SourceCommit $nvidiaRepo 'NVIDIA LARP' $nvidiaCommit
$amd = Get-SourceCommit $amdRepo 'AMD LARP' $amdCommit
Write-Host "NVIDIA source commit: $($nvidia.Commit)"
Write-Host "AMD source commit:    $($amd.Commit)"

$env:RUSTUP_TOOLCHAIN = 'stable'
$nvidiaSource = Expand-SourceCommit $nvidiaRepo 'nvidia' $nvidia.Commit
$amdSource = Expand-SourceCommit $amdRepo 'amd' $amd.Commit
$nvidiaExe = Invoke-LarpBuild 'nvidia' $nvidiaSource $nvidia.Commit
$amdExe = Invoke-LarpBuild 'amd' $amdSource $amd.Commit

$env:SIXSEVEN_NVIDIA_BIN = $nvidiaExe
$env:SIXSEVEN_AMD_BIN = $amdExe
$env:SIXSEVEN_NVIDIA_TAG = $nvidiaTag
$env:SIXSEVEN_AMD_TAG = $amdTag
$env:CARGO_TARGET_DIR = Join-Path $buildRoot 'target\launcher'
Write-Host 'Compiling the Six-Seven Launcher GUI and embedding both source-built LARP binaries.'
& cargo build --release --manifest-path (Join-Path $launcherRoot 'Cargo.toml')
if ($LASTEXITCODE -ne 0) { throw 'Six-Seven Launcher compilation failed.' }

$builtLauncher = Join-Path $env:CARGO_TARGET_DIR 'release\six-seven-launcher.exe'
$destination = Join-Path $launcherRoot 'Six-Seven Launcher.exe'
if (-not (Test-Path -LiteralPath $builtLauncher)) { throw "Launcher output not found: $builtLauncher" }
Copy-Item -LiteralPath $builtLauncher -Destination $destination -Force
Write-Host "Built: $destination"
Get-FileHash -LiteralPath $destination -Algorithm SHA256
