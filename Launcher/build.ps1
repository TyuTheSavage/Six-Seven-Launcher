$ErrorActionPreference = 'Stop'
# Change this value for the next release. File and assembly versions become <version>.0.0.
$LauncherVersion = '3.22'
if ($LauncherVersion -notmatch '^\d+\.\d+$') { throw "LauncherVersion must use major.minor format (for example 3.22); got '$LauncherVersion'." }
$LauncherVersion4 = "$LauncherVersion.0.0"
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$buildDir = Join-Path $PSScriptRoot 'build'
$payload = Join-Path $buildDir 'payload'
function Find-SourceRepo([string]$name) {
    $matches = @(Get-ChildItem -LiteralPath $root -Directory -Filter ($name + '@*'))
    if ($matches.Count -ne 1) { throw "Expected one $name@<revision> source directory beside Launcher; found $($matches.Count)." }
    $matches[0].FullName
}
$amdRepo = Find-SourceRepo 'jaxe-amd'
$jaxeNvidiaRepo = Find-SourceRepo 'jaxe-nvidia'
$foxRepo = Find-SourceRepo 'foxhound'
$amdOut = Join-Path $payload 'amd'
$jaxeNvidiaOut = Join-Path $payload 'jaxe-nvidia'
$nvidiaOut = Join-Path $payload 'nvidia'
New-Item -ItemType Directory -Force $buildDir, $amdOut, $jaxeNvidiaOut, $nvidiaOut | Out-Null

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
        if (-not $python) { throw "Could not download $Url; install Python or use a Windows curl with working HTTPS." }
        & $python.Source -c 'import urllib.request,sys; urllib.request.urlretrieve(sys.argv[1], sys.argv[2])' $Url $part
        if ($LASTEXITCODE -ne 0) { throw "Could not download $Url with Python either." }
    }
    Move-Item -LiteralPath $part -Destination $Path -Force
}

$agilityVersion = '1.620.2'
$agilityTarget = Join-Path $buildDir 'agility'
$agilityPackage = Join-Path $agilityTarget "microsoft.direct3d.d3d12.$agilityVersion.nupkg"
$agilityUrl = "https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.d3d12/$agilityVersion/microsoft.direct3d.d3d12.$agilityVersion.nupkg"
Get-LauncherBuildFile $agilityUrl $agilityPackage
$agilitySha512 = (Get-FileHash -LiteralPath $agilityPackage -Algorithm SHA512).Hash.ToLowerInvariant()
$expectedAgilitySha512 = 'd683ff7f5726906c3f43d299f6cdd4b1cad22f8329ccd27b3492d0a1413d9904102b8d543419bec3b3545c86bf49f6a500ebf42d95c999aa0969e5d693032735'
if ($agilitySha512 -ne $expectedAgilitySha512) { throw "D3D12 Agility SDK SHA-512 mismatch: $agilitySha512" }
Add-Type -AssemblyName System.IO.Compression.FileSystem
$amdTarget = Join-Path $buildDir 'amd-target'
$amdAgilityDir = Join-Path $amdTarget 'release\D3D12'
New-Item -ItemType Directory -Force $amdAgilityDir | Out-Null
$agilityZip = [IO.Compression.ZipFile]::OpenRead($agilityPackage)
try {
    foreach ($entryName in @('build/native/bin/x64/D3D12Core.dll', 'build/native/bin/x64/d3d12SDKLayers.dll')) {
        $entry = $agilityZip.GetEntry($entryName)
        if (-not $entry) { throw "D3D12 Agility package is missing $entryName." }
        $destination = Join-Path $amdAgilityDir (Split-Path $entryName -Leaf)
        $input = $entry.Open()
        try {
            $output = [IO.File]::Open($destination, [IO.FileMode]::Create, [IO.FileAccess]::Write, [IO.FileShare]::None)
            try { $input.CopyTo($output) } finally { $output.Dispose() }
        } finally { $input.Dispose() }
    }
    $licenseEntry = $agilityZip.Entries | Where-Object { $_.FullName -match '(^|/)(LICENSE|LICENSE\.TXT|THIRD-PARTY-NOTICES\.TXT)$' } | Select-Object -First 1
    if ($licenseEntry) {
        $input = $licenseEntry.Open()
        try {
            $output = [IO.File]::Open((Join-Path $amdAgilityDir 'LICENSE.txt'), [IO.FileMode]::Create, [IO.FileAccess]::Write, [IO.FileShare]::None)
            try { $input.CopyTo($output) } finally { $output.Dispose() }
        } finally { $input.Dispose() }
    }
} finally { $agilityZip.Dispose() }
if (-not (Test-Path -LiteralPath (Join-Path $amdAgilityDir 'D3D12Core.dll'))) { throw 'D3D12Core.dll did not stage for the AMD JAXE build.' }

$env:CARGO_TARGET_DIR = $amdTarget
Push-Location $amdRepo
try {
    # Force the launcher-owned runtime to be linked against the staged Agility D3D12Core.
    $hasAgilityBuild = $false
    $buildOutputDir = Join-Path $amdTarget 'release\build'
    if (Test-Path -LiteralPath $buildOutputDir) {
        foreach ($outputFile in Get-ChildItem -LiteralPath $buildOutputDir -Directory -Filter 'jaxe-*' | ForEach-Object { Join-Path $_.FullName 'output' } | Where-Object { Test-Path -LiteralPath $_ }) {
            if ((Get-Content -LiteralPath $outputFile -Raw) -match 'rustc-cfg=agility_runtime') { $hasAgilityBuild = $true; break }
        }
    }
    if (-not $hasAgilityBuild) {
        cargo clean --release -p jaxe
        if ($LASTEXITCODE -ne 0) { throw 'Could not clear the old AMD JAXE binary before enabling Agility.' }
    }
    cargo build --offline --release --locked -p jaxe
    if ($LASTEXITCODE -ne 0) { throw 'AMD runtime build failed.' }
}
finally { Pop-Location }

$env:CARGO_TARGET_DIR = Join-Path $buildDir 'jaxe-nvidia-target'
$nvidiaSdkWorkspace = Join-Path $buildDir 'jaxe-nvidia-sdk-workspace'
$nvidiaDlssSdk = Join-Path $nvidiaSdkWorkspace 'nvidia-sdk\DLSS'
$dlssTag = 'v310.9.16'
$dlssRaw = "https://raw.githubusercontent.com/NVIDIA/DLSS/$dlssTag"
Get-LauncherBuildFile "$dlssRaw/LICENSE.txt" (Join-Path $nvidiaDlssSdk 'LICENSE.txt')
Get-LauncherBuildFile "$dlssRaw/lib/Windows_x86_64/x64/nvsdk_ngx_d.lib" (Join-Path $nvidiaDlssSdk 'lib\Windows_x86_64\x64\nvsdk_ngx_d.lib')
Get-LauncherBuildFile "$dlssRaw/lib/Windows_x86_64/rel/nvngx_dlss.dll" (Join-Path $nvidiaDlssSdk 'lib\Windows_x86_64\rel\nvngx_dlss.dll')
$env:JAXE_DLSS_SDK = $nvidiaDlssSdk
Push-Location $jaxeNvidiaRepo
try { cargo build --offline --locked --profile diag -p jaxe --features diagnostics,dlss,mimalloc; if ($LASTEXITCODE -ne 0) { throw 'JAXE NVIDIA runtime build with DLSS failed.' } }
finally { Remove-Item Env:JAXE_DLSS_SDK -ErrorAction SilentlyContinue; Pop-Location }

$env:CARGO_TARGET_DIR = Join-Path $buildDir 'foxhound-target'
Push-Location $foxRepo
try { cargo build --offline --locked --profile dist -p victory; if ($LASTEXITCODE -ne 0) { throw 'Foxhound runtime build failed.' } }
finally { Pop-Location }

$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
if (-not (Test-Path -LiteralPath $csc)) { throw "C# compiler not found: $csc" }
Remove-Item -LiteralPath $amdOut, $jaxeNvidiaOut, $nvidiaOut -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $amdOut, $jaxeNvidiaOut, $nvidiaOut | Out-Null
& $csc -nologo -target:winexe -platform:x64 -optimize+ ("-out:" + (Join-Path $nvidiaOut 'Foxhound.exe')) `
    -r:System.dll -r:System.Drawing.dll -r:System.Windows.Forms.dll (Join-Path $foxRepo 'launcher\Launcher.cs')
if ($LASTEXITCODE -ne 0) { throw 'Foxhound launcher compilation failed.' }
Copy-Item (Join-Path $buildDir 'foxhound-target\dist\victory.exe') (Join-Path $nvidiaOut 'runtime.exe') -Force
Copy-Item (Join-Path $foxRepo 'LICENSE') (Join-Path $nvidiaOut 'LICENSE.txt') -Force

Copy-Item (Join-Path $buildDir 'amd-target\release\jaxe.exe') (Join-Path $amdOut 'jaxe.exe') -Force
Copy-Item (Join-Path $PSScriptRoot 'JAXE.AMD.ps1') (Join-Path $amdOut 'JAXE.ps1') -Force
Copy-Item (Join-Path $amdRepo 'LICENSE') (Join-Path $amdOut 'LICENSE.txt') -Force
Copy-Item (Join-Path $PSScriptRoot 'AMD-FidelityFX-SDK-LICENSE.md') (Join-Path $amdOut 'FSR-LICENSE.md') -Force
$amdRuntimeOut = Join-Path $amdOut 'D3D12'
New-Item -ItemType Directory -Force $amdRuntimeOut | Out-Null
Copy-Item (Join-Path $amdAgilityDir 'D3D12Core.dll') (Join-Path $amdRuntimeOut 'D3D12Core.dll') -Force
Copy-Item (Join-Path $amdAgilityDir 'd3d12SDKLayers.dll') (Join-Path $amdRuntimeOut 'd3d12SDKLayers.dll') -Force
if (Test-Path -LiteralPath (Join-Path $amdAgilityDir 'LICENSE.txt')) {
    Copy-Item (Join-Path $amdAgilityDir 'LICENSE.txt') (Join-Path $amdRuntimeOut 'LICENSE.txt') -Force
}

$nvidiaDiag = Join-Path $buildDir 'jaxe-nvidia-target\diag'
Copy-Item (Join-Path $nvidiaDiag 'jaxe.exe') (Join-Path $jaxeNvidiaOut 'jaxe.exe') -Force
Copy-Item (Join-Path $jaxeNvidiaRepo 'LICENSE') (Join-Path $jaxeNvidiaOut 'LICENSE.txt') -Force
$revision = (Split-Path $jaxeNvidiaRepo -Leaf).Split('@')[-1]
Set-Content -LiteralPath (Join-Path $jaxeNvidiaOut 'revision.txt') -Value $revision -Encoding ASCII

# Package the NVIDIA JAXE workspace with the runtime. Its launcher can then download NVIDIA's
# licensed SDK files into nvidia-sdk\ and rebuild the diagnostic runtime with DLSS when Cargo exists.
$bundle = Join-Path $buildDir 'payload\jaxe-nvidia-bundle'
Remove-Item -LiteralPath $bundle -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $bundle | Out-Null
foreach ($file in @('Cargo.toml', 'Cargo.lock', 'README.md', 'LICENSE', 'rust-toolchain.toml', 'rustfmt.toml', 'jaxe.ps1', 'jaxe.example.toml', 'Get-NVIDIA-DLSS.cmd', 'Get-D3D12.cmd')) {
    Copy-Item -LiteralPath (Join-Path $jaxeNvidiaRepo $file) -Destination $bundle -Force
}
foreach ($dir in @('.cargo', 'apps', 'crates', 'scripts', 'xtask')) {
    Copy-Item -LiteralPath (Join-Path $jaxeNvidiaRepo $dir) -Destination (Join-Path $bundle $dir) -Recurse -Force
}
# Keep the nested repository unchanged, but make the bundled JAXE UI check both SDK paths and invoke
# the downloader directly (the upstream .cmd ends with pause, which can leave the launch waiting).
$bundleJaxe = Join-Path $bundle 'jaxe.ps1'
$jaxeText = [IO.File]::ReadAllText($bundleJaxe)
$promptPattern = '(?s)    # NVIDIA''s DLSS and frame generation files are not in the package.*?\n    }\r?\n    # The F1 menu''s file:'
$promptReplacement = @'
    # NVIDIA's licensed files are fetched into the same nvidia-sdk paths used by play-nvidia.ps1.
    $sdkRoot = Join-Path $Root 'nvidia-sdk'
    $dlssLibrary = Join-Path $sdkRoot 'DLSS\lib\Windows_x86_64\x64\nvsdk_ngx_d.lib'
    $dlssRuntime = Join-Path $sdkRoot 'DLSS\lib\Windows_x86_64\rel\nvngx_dlss.dll'
    $streamlineRuntime = Join-Path $sdkRoot 'Streamline\bin\x64\sl.interposer.dll'
    if (-not ((Test-Path -LiteralPath $dlssLibrary) -and (Test-Path -LiteralPath $dlssRuntime) -and (Test-Path -LiteralPath $streamlineRuntime))) {
        $q = [Windows.Forms.MessageBox]::Show("NVIDIA's DLSS and frame generation files are not complete yet (about 70 MB, downloaded from NVIDIA's GitHub).`nWithout them, JAXE falls back to the game's stretched picture and frame generation is unavailable.`n`nDownload the missing files now?", 'jaxe', 'YesNo')
        if ($q -eq 'Yes') {
            $downloader = Join-Path $Root 'scripts\get-nvidia-sdks.ps1'
            $powershellExe = Join-Path $env:WINDIR 'System32\WindowsPowerShell\v1.0\powershell.exe'
            $downloadArgs = '-NoLogo -NoProfile -ExecutionPolicy Bypass -File "' + $downloader + '"'
            Start-Process -FilePath $powershellExe -ArgumentList $downloadArgs -WorkingDirectory $Root -Wait | Out-Null
            $dlssReady = (Test-Path -LiteralPath $dlssLibrary) -and (Test-Path -LiteralPath $dlssRuntime)
            $streamlineReady = Test-Path -LiteralPath $streamlineRuntime
            if (-not ($dlssReady -and $streamlineReady)) {
                [void][Windows.Forms.MessageBox]::Show("The NVIDIA SDK download did not finish successfully. JAXE will continue without DLSS; check your connection and try again next launch.", 'jaxe', 'OK', 'Warning')
            }
        }
    }
    # The F1 menu's file:
'@
$patchedJaxe = [regex]::Replace($jaxeText, $promptPattern, $promptReplacement, 1)
if ($patchedJaxe -eq $jaxeText) { throw 'Could not patch the bundled JAXE NVIDIA SDK prompt; upstream source layout changed.' }
[IO.File]::WriteAllText($bundleJaxe, $patchedJaxe, [Text.UTF8Encoding]::new($false))
$bundleDiag = Join-Path $bundle 'target\diag'
New-Item -ItemType Directory -Force $bundleDiag | Out-Null
Copy-Item (Join-Path $nvidiaDiag 'jaxe.exe') (Join-Path $bundleDiag 'jaxe.exe') -Force
Set-Content -LiteralPath (Join-Path $bundleDiag 'built-with.txt') -Value 'diagnostics,dlss,mimalloc' -Encoding ASCII
Add-Type -AssemblyName System.IO.Compression.FileSystem
$package = Join-Path $jaxeNvidiaOut 'package.zip'
[IO.Compression.ZipFile]::CreateFromDirectory($bundle, $package, [IO.Compression.CompressionLevel]::Optimal, $false)
Copy-Item (Join-Path $PSScriptRoot 'JAXE.NVIDIA.bootstrap.ps1') (Join-Path $jaxeNvidiaOut 'bootstrap.ps1') -Force

$chooser = Join-Path $PSScriptRoot 'SixSevenLauncher.cs'
Copy-Item (Join-Path $PSScriptRoot 'Program.cs') $chooser -Force
$chooserSource = [IO.File]::ReadAllText($chooser)
$chooserSource = $chooserSource.Replace('__LAUNCHER_VERSION4__', $LauncherVersion4).Replace('__LAUNCHER_VERSION__', $LauncherVersion)
[IO.File]::WriteAllText($chooser, $chooserSource, [Text.UTF8Encoding]::new($false))
try {
    $exe = Join-Path $PSScriptRoot 'Six-Seven Launcher.exe'
    & $csc -nologo -target:winexe -platform:x64 -optimize+ ("-out:" + $exe) ("-win32icon:" + (Join-Path $PSScriptRoot 'icon.ico')) `
        -r:System.dll -r:System.Drawing.dll -r:System.Windows.Forms.dll `
        ("-resource:" + (Join-Path $nvidiaOut 'Foxhound.exe') + ',SixSeven.NVIDIA.Foxhound.exe') `
        ("-resource:" + (Join-Path $nvidiaOut 'runtime.exe') + ',SixSeven.NVIDIA.runtime.exe') `
        ("-resource:" + (Join-Path $nvidiaOut 'LICENSE.txt') + ',SixSeven.NVIDIA.LICENSE.txt') `
        ("-resource:" + (Join-Path $jaxeNvidiaOut 'package.zip') + ',SixSeven.JAXENVIDIA.package.zip') `
        ("-resource:" + (Join-Path $jaxeNvidiaOut 'revision.txt') + ',SixSeven.JAXENVIDIA.revision.txt') `
        ("-resource:" + (Join-Path $jaxeNvidiaOut 'bootstrap.ps1') + ',SixSeven.JAXENVIDIA.bootstrap.ps1') `
        ("-resource:" + (Join-Path $amdOut 'jaxe.exe') + ',SixSeven.JAXEAMD.jaxe.exe') `
        ("-resource:" + (Join-Path $amdOut 'JAXE.ps1') + ',SixSeven.JAXEAMD.JAXE.ps1') `
        ("-resource:" + (Join-Path $amdOut 'LICENSE.txt') + ',SixSeven.JAXEAMD.LICENSE.txt') `
        ("-resource:" + (Join-Path $amdOut 'FSR-LICENSE.md') + ',SixSeven.JAXEAMD.FSR-LICENSE.md') `
        ("-resource:" + (Join-Path $amdRuntimeOut 'D3D12Core.dll') + ',SixSeven.JAXEAMD.D3D12Core.dll') `
        ("-resource:" + (Join-Path $amdRuntimeOut 'd3d12SDKLayers.dll') + ',SixSeven.JAXEAMD.d3d12SDKLayers.dll') `
        ("-resource:" + (Join-Path $amdRuntimeOut 'LICENSE.txt') + ',SixSeven.JAXEAMD.D3D12.LICENSE.txt') `
        $chooser
    if ($LASTEXITCODE -ne 0) { throw 'Combined launcher compilation failed.' }
} finally { Remove-Item -LiteralPath $chooser -Force -ErrorAction SilentlyContinue }
Get-Item $exe | Select-Object FullName, Length
Get-FileHash $exe -Algorithm SHA256 | Select-Object Hash
