$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$buildDir = Join-Path $PSScriptRoot 'build'
$payload = Join-Path $buildDir 'payload'
function Find-SourceRepo([string]$name) {
    $matches = @(Get-ChildItem -LiteralPath $root -Directory -Filter ($name + '@*'))
    if ($matches.Count -ne 1) { throw "Expected one $name@<revision> source directory beside Launcher; found $($matches.Count)." }
    $matches[0].FullName
}
$amdRepo = Find-SourceRepo 'jaxe'
$foxRepo = Find-SourceRepo 'foxhound'
$amdOut = Join-Path $payload 'amd'
$nvidiaOut = Join-Path $payload 'nvidia'
New-Item -ItemType Directory -Force $buildDir, $amdOut, $nvidiaOut | Out-Null

$env:CARGO_TARGET_DIR = Join-Path $buildDir 'amd-target'
Push-Location $amdRepo
try { cargo build --offline --release --locked -p jaxe; if ($LASTEXITCODE -ne 0) { throw 'AMD runtime build failed.' } }
finally { Pop-Location }

$env:CARGO_TARGET_DIR = Join-Path $buildDir 'foxhound-target'
Push-Location $foxRepo
try { cargo build --offline --locked --profile dist -p victory; if ($LASTEXITCODE -ne 0) { throw 'Foxhound runtime build failed.' } }
finally { Pop-Location }

$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
if (-not (Test-Path -LiteralPath $csc)) { throw "C# compiler not found: $csc" }
Remove-Item -LiteralPath $amdOut, $nvidiaOut -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $amdOut, $nvidiaOut | Out-Null
& $csc -nologo -target:winexe -platform:x64 -optimize+ ("-out:" + (Join-Path $nvidiaOut 'Foxhound.exe')) `
    -r:System.dll -r:System.Drawing.dll -r:System.Windows.Forms.dll (Join-Path $foxRepo 'launcher\Launcher.cs')
if ($LASTEXITCODE -ne 0) { throw 'Foxhound launcher compilation failed.' }
Copy-Item (Join-Path $buildDir 'foxhound-target\dist\victory.exe') (Join-Path $nvidiaOut 'runtime.exe') -Force
Copy-Item (Join-Path $foxRepo 'LICENSE') (Join-Path $nvidiaOut 'LICENSE.txt') -Force
Copy-Item (Join-Path $buildDir 'amd-target\release\jaxe.exe') (Join-Path $amdOut 'jaxe.exe') -Force
Copy-Item (Join-Path $PSScriptRoot 'JAXE.AMD.ps1') (Join-Path $amdOut 'JAXE.ps1') -Force
Copy-Item (Join-Path $amdRepo 'LICENSE') (Join-Path $amdOut 'LICENSE.txt') -Force
Copy-Item (Join-Path $PSScriptRoot 'AMD-FidelityFX-SDK-LICENSE.md') (Join-Path $amdOut 'FSR-LICENSE.md') -Force

$chooser = Join-Path $PSScriptRoot 'SixSevenLauncher.cs'
Copy-Item (Join-Path $PSScriptRoot 'Program.cs') $chooser -Force
try {
    $exe = Join-Path $PSScriptRoot 'Six-Seven Launcher.exe'
    & $csc -nologo -target:winexe -platform:x64 -optimize+ ("-out:" + $exe) ("-win32icon:" + (Join-Path $PSScriptRoot 'icon.ico')) `
        -r:System.dll -r:System.Drawing.dll -r:System.Windows.Forms.dll `
        ("-resource:" + (Join-Path $nvidiaOut 'Foxhound.exe') + ',SixSeven.NVIDIA.Foxhound.exe') `
        ("-resource:" + (Join-Path $nvidiaOut 'runtime.exe') + ',SixSeven.NVIDIA.runtime.exe') `
        ("-resource:" + (Join-Path $nvidiaOut 'LICENSE.txt') + ',SixSeven.NVIDIA.LICENSE.txt') `
        ("-resource:" + (Join-Path $amdOut 'jaxe.exe') + ',SixSeven.AMD.jaxe.exe') `
        ("-resource:" + (Join-Path $amdOut 'JAXE.ps1') + ',SixSeven.AMD.JAXE.ps1') `
        ("-resource:" + (Join-Path $amdOut 'LICENSE.txt') + ',SixSeven.AMD.LICENSE.txt') `
        ("-resource:" + (Join-Path $amdOut 'FSR-LICENSE.md') + ',SixSeven.AMD.FSR-LICENSE.md') `
        $chooser
    if ($LASTEXITCODE -ne 0) { throw 'Combined launcher compilation failed.' }
} finally { Remove-Item -LiteralPath $chooser -Force -ErrorAction SilentlyContinue }
Get-Item $exe | Select-Object FullName, Length
Get-FileHash $exe -Algorithm SHA256 | Select-Object Hash
