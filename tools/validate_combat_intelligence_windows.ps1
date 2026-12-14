$ErrorActionPreference = 'Stop'
$name = 'ArithmeticWarfare-Genesis-Combat-Intelligence-Feedback-Preview-Windows-x64'
$root = (Resolve-Path "unpacked/$name").Path
$evidence = (New-Item -ItemType Directory -Force combat-intelligence-evidence).FullName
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

foreach ($profile in @('320x200:60','640x360:60','960x540:60','960x540:120')) {
    $resolution, $fps = $profile.Split(':')
    $label = "$resolution-$fps"
    $active = 0.0
    for ($round = 1; $active -lt 60; $round++) {
        if ($round -gt 24) { throw "$label did not accumulate 60 active seconds" }
        $log = "$evidence/$label-round-$round.txt"
        $arguments = @('--native','--gunplay-preview','--hostility-preview','--combat-intelligence-preview','--no-mouse','--resolution',$resolution,'--fps',$fps,'--seconds','16',"`"$lab`"")
        if ($round -eq 1 -and $label -eq '960x540-60') {
            $arguments += @('--capture-frame',"`"$evidence/combat-initial.bmp`"")
        }
        $process = Start-Process -FilePath $exe -ArgumentList $arguments -WorkingDirectory $env:RUNNER_TEMP -WindowStyle Hidden -RedirectStandardError $log -PassThru
        $peak = 0L
        while (!$process.WaitForExit(250)) {
            try {
                $process.Refresh()
                $peak = [Math]::Max($peak, $process.PeakWorkingSet64)
            } catch [InvalidOperationException] {
                if (!$process.HasExited) { throw }
            }
        }
        if ($process.ExitCode -ne 0) { throw "$label failed: $($process.ExitCode)" }
        $metrics = Get-Content $log -Raw
        if ($metrics -notmatch 'active_seconds=([0-9]+\.[0-9]+)') { throw "$label has no active duration" }
        $active += [double]::Parse($Matches[1], [Globalization.CultureInfo]::InvariantCulture)
        "peak_working_set_bytes_sampled=$peak" | Add-Content $log
    }
}
foreach ($mode in @('historical','accessible')) {
    $flags = @('--native','--gunplay-preview','--hostility-preview')
    if ($mode -eq 'accessible') { $flags += @('--combat-intelligence-preview','--reduced-effects','--mono') }
    & $exe @flags --no-mouse --resolution 960x540 --fps 60 --seconds 2 --capture-frame "$evidence/$mode-initial.bmp" $lab
    if ($LASTEXITCODE) { throw "$mode smoke test failed" }
}
