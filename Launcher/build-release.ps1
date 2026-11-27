$ErrorActionPreference = 'Stop'
$workspace = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$repo = if (Test-Path -LiteralPath (Join-Path $workspace 'target\diag\victory.exe')) { $workspace } else { Join-Path $workspace 'VIctory-Belobug-AMD' }
$target = Join-Path $PSScriptRoot 'runtime-build\target'
$triple = 'x86_64-pc-windows-msvc'
$runtime = Join-Path $repo 'target\diag\victory.exe'
$play = Join-Path $repo 'scripts\play.ps1'
if (-not (Test-Path -LiteralPath $runtime)) { throw "Missing prebuilt runtime: $runtime" }
if (-not (Test-Path -LiteralPath $play)) { throw "Missing play script: $play" }
$env:CARGO_TARGET_DIR = $target
$env:RUSTFLAGS = '-C target-feature=+crt-static'

Write-Host "Embedding exact runtime: $runtime"
Write-Host "Embedding exact launcher script: $play"
Write-Host "Embedding icon: $(Join-Path $PSScriptRoot 'icon.ico')"
$launcher = Join-Path $PSScriptRoot 'launcher\Cargo.toml'
cargo build --locked --release --target $triple --manifest-path $launcher
if ($LASTEXITCODE -ne 0) { throw 'GUI launcher build failed.' }

$built = Join-Path $target "$triple\release\victory-launcher.exe"
$out = Join-Path $PSScriptRoot 'VIctoryLauncher.exe'
Copy-Item -LiteralPath $built -Destination $out -Force
Write-Host "Release executable: $out"
Write-Host ('Size: {0:N1} MB' -f ((Get-Item $out).Length / 1MB))
