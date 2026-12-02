$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$buildDir = Join-Path $PSScriptRoot 'build'
$payload = Join-Path $buildDir 'payload'
$amdRepo = Join-Path $root 'victory-amd'
$foxRepo = Join-Path $root 'foxhound'
$amdOut = Join-Path $payload 'amd'
$nvidiaOut = Join-Path $payload 'nvidia'
New-Item -ItemType Directory -Force $buildDir, $amdOut, $nvidiaOut | Out-Null

$env:CARGO_TARGET_DIR = Join-Path $buildDir 'amd-target'
Push-Location $amdRepo
try { cargo build --offline --release --locked -p victory; if ($LASTEXITCODE -ne 0) { throw 'AMD runtime build failed.' } }
finally { Pop-Location }

$env:CARGO_TARGET_DIR = Join-Path $buildDir 'foxhound-target'
Push-Location $foxRepo
try { cargo build --offline --locked --profile dist -p victory; if ($LASTEXITCODE -ne 0) { throw 'Foxhound runtime build failed.' } }
finally { Pop-Location }

$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
if (-not (Test-Path -LiteralPath $csc)) { throw "C# compiler not found: $csc" }
& $csc -nologo -target:winexe -platform:x64 -optimize+ ("-out:" + (Join-Path $nvidiaOut 'Foxhound.exe')) `
    -r:System.dll -r:System.Drawing.dll -r:System.Windows.Forms.dll (Join-Path $foxRepo 'launcher\Launcher.cs')
if ($LASTEXITCODE -ne 0) { throw 'Foxhound launcher compilation failed.' }
Copy-Item (Join-Path $buildDir 'foxhound-target\dist\victory.exe') (Join-Path $nvidiaOut 'victory.exe') -Force
Copy-Item (Join-Path $foxRepo 'LICENSE') (Join-Path $nvidiaOut 'LICENSE.txt') -Force
Copy-Item (Join-Path $buildDir 'amd-target\release\victory.exe') (Join-Path $amdOut 'victory.exe') -Force
Copy-Item (Join-Path $PSScriptRoot 'VIctory.AMD.ps1') (Join-Path $amdOut 'VIctory.ps1') -Force
Copy-Item (Join-Path $amdRepo 'LICENSE') (Join-Path $amdOut 'LICENSE.txt') -Force
Copy-Item (Join-Path $amdRepo 'third_party\AMD-FidelityFX-SDK-LICENSE.md') (Join-Path $amdOut 'FSR-LICENSE.md') -Force

$chooser = Join-Path $PSScriptRoot 'VIctoryGPU.cs'
Copy-Item (Join-Path $PSScriptRoot 'Program.cs') $chooser -Force
try {
    $exe = Join-Path $PSScriptRoot 'VIctory-Launcher.exe'
    & $csc -nologo -target:winexe -platform:x64 -optimize+ ("-out:" + $exe) ("-win32icon:" + (Join-Path $PSScriptRoot 'icon.ico')) `
        -r:System.dll -r:System.Drawing.dll -r:System.Windows.Forms.dll `
        ("-resource:" + (Join-Path $nvidiaOut 'Foxhound.exe') + ',VIctoryGPU.NVIDIA.Foxhound.exe') `
        ("-resource:" + (Join-Path $nvidiaOut 'victory.exe') + ',VIctoryGPU.NVIDIA.victory.exe') `
        ("-resource:" + (Join-Path $nvidiaOut 'LICENSE.txt') + ',VIctoryGPU.NVIDIA.LICENSE.txt') `
        ("-resource:" + (Join-Path $amdOut 'victory.exe') + ',VIctoryGPU.AMD.victory.exe') `
        ("-resource:" + (Join-Path $amdOut 'VIctory.ps1') + ',VIctoryGPU.AMD.VIctory.ps1') `
        ("-resource:" + (Join-Path $amdOut 'LICENSE.txt') + ',VIctoryGPU.AMD.LICENSE.txt') `
        ("-resource:" + (Join-Path $amdOut 'FSR-LICENSE.md') + ',VIctoryGPU.AMD.FSR-LICENSE.md') `
        $chooser
    if ($LASTEXITCODE -ne 0) { throw 'Combined launcher compilation failed.' }
} finally { Remove-Item -LiteralPath $chooser -Force -ErrorAction SilentlyContinue }
Get-Item $exe | Select-Object FullName, Length
Get-FileHash $exe -Algorithm SHA256 | Select-Object Hash
