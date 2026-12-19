$ErrorActionPreference = 'Stop'
$name = 'ArithmeticWarfare-Genesis-First-GPU-Contact-Windows-x64'
$stage = (New-Item -ItemType Directory "$env:RUNNER_TEMP/$name").FullName
$res = (New-Item -ItemType Directory "$stage/resources").FullName
$evidence = (New-Item -ItemType Directory -Force gpu-evidence).FullName
Copy-Item build/GpuFoundation.exe $stage
Copy-Item bfsdl/assets/founder-runtime.mesh,bfsdl/assets/founder-skin.rgb $res
Copy-Item LICENSE $stage
Copy-Item docs/first-gpu-contact.md "$stage/RUN.md"
Copy-Item tools/gpu/Run-GPU-Probe.bat $stage
$sdlLicense = Get-ChildItem "$env:USERPROFILE/.cargo/registry/src" -Recurse -File -Filter LICENSE.txt |
    Where-Object { $_.FullName -match 'sdl3-src-3\.4\.22[\\/]SDL[\\/]LICENSE.txt$' } | Select-Object -First 1
if (!$sdlLicense) { throw 'SDL license not found' }
Copy-Item $sdlLicense.FullName "$stage/SDL-LICENSE.txt"

$sdk = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits/10/bin'
function Find-Compiler($name) {
    $command = Get-Command "$name.exe" -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }
    return (Get-ChildItem $sdk -Recurse -File -Filter "$name.exe" -ErrorAction SilentlyContinue |
        Where-Object { $_.Directory.Name -eq 'x64' } | Sort-Object FullName -Descending | Select-Object -First 1).FullName
}
$dxc = Find-Compiler 'dxc'
$fxc = Find-Compiler 'fxc'
if (!$dxc -and !$fxc) { throw 'The runner has neither dxc nor fxc in the installed Windows SDK' }
$stageNames = @(@('vert','vs','VSMain'),@('frag','ps','PSMain'))
foreach ($entry in $stageNames) {
    $kind,$target,$symbol = $entry
    if ($dxc) {
        & $dxc -T "${target}_6_0" -E $symbol -Fo "$res/first-mesh.$kind.dxil" tools/gpu/first_mesh.hlsl
        if ($LASTEXITCODE -ne 0) { throw "DXIL compile failed for $kind" }
    } else {
        & $fxc /nologo /T "${target}_5_1" /E $symbol /Fo "$res/first-mesh.$kind.dxbc" tools/gpu/first_mesh.hlsl
        if ($LASTEXITCODE -ne 0) { throw "DXBC compile failed for $kind" }
    }
}
$compiler = if ($dxc) { $dxc } else { $fxc }
"Shader compiler: $([IO.Path]::GetFileName($compiler)) $((Get-Item $compiler).VersionInfo.FileVersion)" | Set-Content "$evidence/diagnostic-ci.txt"
& "$stage/GpuFoundation.exe" direct3d12 --check-assets >> "$evidence/diagnostic-ci.txt"
if ($LASTEXITCODE -ne 0) { throw 'Packaged D3D12 resources failed inspection' }
if (Test-Path "$res/first-mesh.vert.spv") {
    & "$stage/GpuFoundation.exe" vulkan --check-assets >> "$evidence/diagnostic-ci.txt"
    if ($LASTEXITCODE -ne 0) { throw 'Packaged Vulkan resources failed inspection' }
}
$bytes = [IO.File]::ReadAllBytes("$stage/GpuFoundation.exe")
$pe = [BitConverter]::ToInt32($bytes,60)
if ([BitConverter]::ToUInt32($bytes,$pe) -ne 0x4550 -or [BitConverter]::ToUInt16($bytes,$pe+4) -ne 0x8664) {
    throw 'Invalid Windows x64 PE'
}
'PE Windows x64' | Add-Content "$evidence/diagnostic-ci.txt"
"Authenticode: $((Get-AuthenticodeSignature "$stage/GpuFoundation.exe").Status)" | Add-Content "$evidence/diagnostic-ci.txt"
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
$dumpbin = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -find 'VC\Tools\MSVC\**\bin\Hostx64\x64\dumpbin.exe' | Select-Object -First 1
if (!$dumpbin) { throw 'MSVC dumpbin not found' }
$imports = & $dumpbin /DEPENDENTS "$stage/GpuFoundation.exe" | Out-String
if ($LASTEXITCODE -ne 0 -or $imports -match '(?i)SDL3\.dll|vcruntime\d+\.dll') { throw 'Unexpected dynamic runtime imports' }
$imports | Set-Content "$evidence/imports.txt"
# A hosted runner may have no usable display adapter. Preserve the reason.
$probe = Start-Process "$stage/GpuFoundation.exe" -ArgumentList 'direct3d12' -WorkingDirectory $env:RUNNER_TEMP -WindowStyle Hidden -RedirectStandardOutput "$evidence/runner-gpu.txt" -RedirectStandardError "$evidence/runner-gpu-errors.txt" -PassThru
if ($probe.WaitForExit(10000)) {
    "Hosted runner GPU probe exit code: $($probe.ExitCode)" | Add-Content "$evidence/diagnostic-ci.txt"
} else {
    Stop-Process -Id $probe.Id
    'Hosted runner GPU probe timed out.' | Add-Content "$evidence/diagnostic-ci.txt"
}
Get-Content "$evidence/runner-gpu.txt","$evidence/runner-gpu-errors.txt" | Add-Content "$evidence/diagnostic-ci.txt"
if ($probe.HasExited -and $probe.ExitCode -eq 0) {
    $mesh = Start-Process "$stage/GpuFoundation.exe" -ArgumentList 'direct3d12','--mesh' -WorkingDirectory $env:RUNNER_TEMP -WindowStyle Hidden -RedirectStandardOutput "$evidence/runner-mesh.txt" -RedirectStandardError "$evidence/runner-mesh-errors.txt" -PassThru
    if (!$mesh.WaitForExit(20000)) {
        Stop-Process -Id $mesh.Id
        throw 'Hosted runner mesh probe timed out'
    }
    Get-Content "$evidence/runner-mesh.txt","$evidence/runner-mesh-errors.txt" | Add-Content "$evidence/diagnostic-ci.txt"
    if ($mesh.ExitCode -ne 0) {
        Get-Content "$evidence/runner-mesh.txt","$evidence/runner-mesh-errors.txt"
        throw "Hosted runner mesh probe failed: $($mesh.ExitCode)"
    }
}
'Intel Iris Xe physical verification remains pending.' | Add-Content "$evidence/diagnostic-ci.txt"
Copy-Item "$evidence/diagnostic-ci.txt" $stage
$manifest = foreach ($file in (Get-ChildItem $stage -Recurse -File | Sort-Object FullName)) {
    "$((Get-FileHash $file.FullName).Hash.ToLowerInvariant())  $($file.FullName.Substring($stage.Length+1).Replace('\','/'))"
}
$manifest | Set-Content "$stage/SHA256SUMS" -Encoding ascii
New-Item -ItemType Directory -Force dist | Out-Null
Compress-Archive -LiteralPath $stage -DestinationPath "dist/$name.zip"
(Get-FileHash "dist/$name.zip").Hash.ToLowerInvariant() + "  $name.zip" | Set-Content "dist/$name.zip.sha256" -Encoding ascii
$verify = (New-Item -ItemType Directory "$env:RUNNER_TEMP/gpu-contact-unzip").FullName
Expand-Archive "dist/$name.zip" "$verify"
Push-Location $env:RUNNER_TEMP
try {
    & "$verify/$name/Run-GPU-Probe.bat" direct3d12 --check-assets
    if ($LASTEXITCODE -ne 0) { throw 'BAT failed from extracted ZIP' }
} finally { Pop-Location }
