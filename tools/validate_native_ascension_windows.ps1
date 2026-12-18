$ErrorActionPreference = 'Stop'
$name = 'ArithmeticWarfare-Genesis-Anatomical-Ascension-Preview-Windows-x64'
$root = (Resolve-Path "unpacked/$name").Path
$evidence = (New-Item -ItemType Directory -Force native-ascension-evidence).FullName
$exe = Join-Path $root 'ArithmeticWarfare.exe'
$lab = Join-Path $root 'gunplay-lab-550.bf'
Get-FileHash $exe, "dist/$name.zip" | Format-List | Out-File "$evidence/hashes.txt"
Get-AuthenticodeSignature $exe | Format-List | Out-File "$evidence/authenticode.txt"
$bytes = [IO.File]::ReadAllBytes($exe)
$pe = [BitConverter]::ToInt32($bytes, 60)
if ([BitConverter]::ToUInt32($bytes, $pe) -ne 0x4550 -or
    [BitConverter]::ToUInt16($bytes, $pe + 4) -ne 0x8664) {
    throw 'Expected a Windows PE x64 executable'
}
'PE machine: 0x8664' | Out-File "$evidence/architecture.txt"
Copy-Item native-linkage.txt "$evidence/native-linkage.txt"

$launcher = Start-Process -FilePath $exe -WorkingDirectory $env:RUNNER_TEMP -WindowStyle Hidden -RedirectStandardError "$evidence/launcher.txt" -PassThru
try {
    if ($launcher.WaitForExit(2000)) { throw "Launcher exited unexpectedly ($($launcher.ExitCode))" }
    'Launcher remained active after two seconds with no arguments.' | Add-Content "$evidence/launcher.txt"
} finally {
    if (!$launcher.HasExited) { Stop-Process -Id $launcher.Id }
}

$isolated = (New-Item -ItemType Directory "$env:RUNNER_TEMP/aw-native-only").FullName
Copy-Item $exe $isolated
$isolatedExe = Join-Path $isolated 'ArithmeticWarfare.exe'
Push-Location $isolated
try {
    if (Get-ChildItem -Recurse -Filter '*.bf') { throw 'Brainfuck artifact in independent directory' }
    & $isolatedExe --native-core-preview --resolution 960x540 --fps 60 --no-mouse --seconds 2 --capture-frame "$evidence/native-initial.bmp" 2> "$evidence/independence.txt"
    if ($LASTEXITCODE -ne 0 -or !(Test-Path "$evidence/native-initial.bmp")) { throw 'Independent native execution failed' }
} finally { Pop-Location }


foreach ($bat in @('Play-Anatomical-Ascension','Play-Performance','Play-120FPS','Play-Reference')) {
    & (Join-Path $root "$bat.bat") --seconds 1 --no-mouse 2> "$evidence/$bat.txt"
    if ($LASTEXITCODE -ne 0) { throw "$bat failed" }
}

$env:AW_SDL_VALIDATION = '1'
foreach ($resolution in @('960x540','1280x720')) {
    foreach ($fps in @(60,120)) {
        foreach ($profile in @('reference','industrial','anatomical','combined')) {
            $active = 0.0
            $target = if ($profile -eq 'combined' -and $fps -eq 60) { 60 } else { 24 }
            $prefix = "$resolution-$fps-$profile"
            for ($round=1; $active -lt $target; $round++) {
                if ($round -gt 20) { throw "$prefix did not reach $target active seconds" }
                $arguments = @('--native-core-preview','--no-mouse','--resolution',$resolution,'--fps',"$fps",'--seconds','12')
                if ($profile -in @('industrial','combined')) { $arguments += '--industrial-preview' }
                if ($profile -in @('anatomical','combined')) { $arguments += '--anatomical-preview' }
                if ($round -eq 1) {
                    $arguments += @('--capture-frame', ('"' + "$evidence/$prefix.bmp" + '"'))
                }
                $log = "$evidence/$prefix-round-$round.txt"
                $process = Start-Process -FilePath $exe -ArgumentList $arguments -WorkingDirectory $env:RUNNER_TEMP -WindowStyle Hidden -RedirectStandardError $log -PassThru
                $peak = 0L
                while (!$process.WaitForExit(250)) {
                    try { $process.Refresh(); $peak = [Math]::Max($peak, $process.PeakWorkingSet64) }
                    catch [InvalidOperationException] { if (!$process.HasExited) { throw } }
                }
                if ($process.ExitCode -ne 0) { throw "$prefix round $round failed: $($process.ExitCode)" }
                $metrics = Get-Content $log -Raw
                if ($metrics -notmatch 'active_seconds=([0-9]+\.[0-9]+)') { throw "$prefix has no active duration" }
                $active += [double]::Parse($Matches[1], [Globalization.CultureInfo]::InvariantCulture)
                "peak_working_set_bytes_sampled=$peak" | Add-Content $log
            }
        }
    }
}
