$ErrorActionPreference = 'Stop'
$name = 'ArithmeticWarfare-Genesis-Hostility-Evolution-Preview-Windows-x64'
$root = (Resolve-Path "unpacked/$name").Path
$evidence = (New-Item -ItemType Directory -Force hostility-evidence).FullName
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

foreach ($profile in @('320x200:60','640x360:60','960x540:60','960x540:120','960x540:60:sprites')) {
    $resolution, $fps, $sprites = $profile.Split(':')
    $label = "$resolution-$fps"
    $arguments = @('--native','--gunplay-preview','--no-mouse','--resolution',$resolution,'--fps',$fps,'--seconds','61',"`"$lab`"")
    if ($sprites) { $label += '-sprites' }
    else { $arguments += '--hostility-preview' }
    if ($fps -eq '60' -and $resolution -eq '960x540') {
        $arguments += @('--capture-frame',"`"$evidence/$label.bmp`"")
    }
    $process = Start-Process -FilePath $exe -ArgumentList $arguments -WorkingDirectory $env:RUNNER_TEMP -WindowStyle Hidden -RedirectStandardError "$evidence/$label.txt" -PassThru
    $peak = 0L
    $last = 0L
    while (!$process.WaitForExit(250)) {
        $process.Refresh()
        try {
            $last = $process.WorkingSet64
            $peak = [Math]::Max($peak, $process.PeakWorkingSet64)
        } catch [InvalidOperationException] {
            if (!$process.HasExited) { throw }
        }
    }
    if ($process.ExitCode -ne 0) { throw "$label failed: $($process.ExitCode)" }
    $metrics = Get-Content "$evidence/$label.txt" -Raw
    if ($metrics -notmatch 'active_seconds=([0-9]+\.[0-9]+)' -or [double]$Matches[1] -lt 60) {
        throw "$label did not measure 60 active seconds"
    }
    if ($metrics -notmatch 'dropped_frames=(\d+)') { throw "$label did not report pacing" }
    "missed_presentation_deadlines=$($Matches[1]) peak_working_set_bytes_sampled=$peak last_working_set_bytes_sampled=$last" | Add-Content "$evidence/$label.txt"
}
