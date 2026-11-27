$ErrorActionPreference = 'Stop'
$workspace = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$nvidiaRepo = Join-Path $workspace 'VIctory-NVIDIA'
$play = Join-Path $nvidiaRepo 'scripts\play-foxhound.ps1'
if (-not (Test-Path -LiteralPath $play)) { throw "The NVIDIA launch script is missing: $play" }

$cargoHome = Join-Path $PSScriptRoot 'runtime-build\cargo-home'
$oldCargoHome = $env:CARGO_HOME
$oldRustupHome = $env:RUSTUP_HOME
$oldRuntime = $env:VICTORY_NVIDIA_RUNTIME
$oldPlay = $env:VICTORY_NVIDIA_PLAY
$oldTarget = $env:CARGO_TARGET_DIR
$oldFlags = $env:RUSTFLAGS
$resolvedRustupHome = if ($oldRustupHome) { $oldRustupHome } else { (rustup show home).Trim() }
$target = Join-Path $PSScriptRoot 'runtime-build\target'
$runtime = Join-Path $target 'release\victory.exe'
$launcher = Join-Path $PSScriptRoot 'launcher\Cargo.toml'
$out = Join-Path $PSScriptRoot 'VIctoryLauncher.exe'
try {
    $env:CARGO_HOME = $cargoHome
    $env:RUSTUP_HOME = $resolvedRustupHome
    $env:CARGO_TARGET_DIR = $target
    Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue
    Push-Location -LiteralPath $nvidiaRepo
    try {
        Write-Host 'Building the NVIDIA runtime with the pinned Rust toolchain...'
        cargo build --release --locked -p victory
        if ($LASTEXITCODE -ne 0) { throw 'NVIDIA runtime build failed.' }
    } finally { Pop-Location }
    if (-not (Test-Path -LiteralPath $runtime)) { throw "The NVIDIA build did not produce $runtime" }
    $env:VICTORY_NVIDIA_RUNTIME = $runtime
    $env:VICTORY_NVIDIA_PLAY = $play
    $env:RUSTFLAGS = '-C target-feature=+crt-static'
    Write-Host "Embedding NVIDIA runtime: $runtime"
    cargo build --locked --release --target x86_64-pc-windows-msvc --manifest-path $launcher
    if ($LASTEXITCODE -ne 0) { throw 'Rust launcher build failed.' }
} finally {
    foreach ($entry in @(@('CARGO_HOME', $oldCargoHome), @('RUSTUP_HOME', $oldRustupHome), @('VICTORY_NVIDIA_RUNTIME', $oldRuntime), @('VICTORY_NVIDIA_PLAY', $oldPlay), @('CARGO_TARGET_DIR', $oldTarget), @('RUSTFLAGS', $oldFlags))) {
        if ($null -eq $entry[1]) { Remove-Item "Env:$($entry[0])" -ErrorAction SilentlyContinue }
        else { Set-Item "Env:$($entry[0])" $entry[1] }
    }
}

$built = Join-Path $target 'x86_64-pc-windows-msvc\release\victory-launcher.exe'
try {
    Copy-Item -LiteralPath $built -Destination $out -Force
} catch {
    $out = Join-Path $PSScriptRoot 'VIctoryLauncher-fixed.exe'
    Copy-Item -LiteralPath $built -Destination $out -Force
    Write-Warning "The regular launcher was in use; wrote the new build to $out instead."
}
Write-Host "Release executable: $out"
Write-Host ('Size: {0:N1} MB' -f ((Get-Item $out).Length / 1MB))
