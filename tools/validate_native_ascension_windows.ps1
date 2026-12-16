$ErrorActionPreference = 'Stop'
$name = 'ArithmeticWarfare-Genesis-Configuration-First-Preview-Windows-x64'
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

# Run from a different directory so discovery must use the executable location.
$editable = Join-Path $root 'config/movement.toml'
$reference = Join-Path $root 'config/movement.default.toml'
$original = [IO.File]::ReadAllBytes($editable)
$exeHash = (Get-FileHash $exe).Hash
$custom = [IO.File]::ReadAllText($reference).Replace('walk_speed_percent = 100', 'walk_speed_percent = 110')
$alternate = Join-Path $evidence 'alternate.toml'
[IO.File]::WriteAllText($alternate, $custom)
$env:AW_MOVEMENT_VALIDATION = '1'
function Test-MovementProfile($label, $expected, [string[]]$extra = @()) {
    $log = Join-Path $evidence "movement-$label.txt"
    $args = @('--native-core-preview','--no-mouse','--seconds','1') + $extra
    $profileHash = (Get-FileHash $editable).Hash
    $process = Start-Process -FilePath $exe -ArgumentList $args -WorkingDirectory $env:RUNNER_TEMP -WindowStyle Hidden -RedirectStandardError $log -PassThru -Wait
    if ($process.ExitCode -ne 0 -or (Get-Content $log -Raw) -notmatch "probe_walk_subunits=$expected(?:\r?\n|$)") {
        throw "Movement profile $label failed. See $log"
    }
    if ((Get-FileHash $exe).Hash -ne $exeHash -or (Get-FileHash $editable).Hash -ne $profileHash) {
        throw "Unexpected executable or profile modification during $label"
    }
    "executable_sha256=$exeHash editable_sha256=$profileHash" | Add-Content $log
}
try {
    Test-MovementProfile A 9600
    [IO.File]::WriteAllText($editable, $custom)
    Test-MovementProfile B 10560
    [IO.File]::WriteAllBytes($editable, $original)
    Test-MovementProfile A-restored 9600
    Test-MovementProfile alternate 10560 @('--movement-config', ('"' + $alternate + '"'))
    Test-MovementProfile reference 9600 @('--movement-config', ('"' + $reference + '"'))
    [IO.File]::WriteAllText($editable, $custom.Replace('walk_speed_percent = 110', 'walk_speed_percent = -110'))
    $invalidHash = (Get-FileHash $editable).Hash
    $bad = Join-Path $evidence 'movement-invalid.txt'
    $result = Start-Process -FilePath $exe -ArgumentList '--native-core-preview','--no-mouse','--seconds','1' -WorkingDirectory $env:RUNNER_TEMP -WindowStyle Hidden -RedirectStandardError $bad -PassThru -Wait
    if ($result.ExitCode -eq 0 -or (Get-Content $bad -Raw) -notmatch 'movement.toml.*walk_speed' -or (Get-FileHash $editable).Hash -ne $invalidHash) {
        throw 'Invalid movement profile was accepted, overwritten, or lacked a diagnostic'
    }
    Test-MovementProfile invalid-with-reference 9600 @('--movement-config', ('"' + $reference + '"'))
} finally {
    [IO.File]::WriteAllBytes($editable, $original)
    Remove-Item Env:AW_MOVEMENT_VALIDATION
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

$env:AW_SDL_VALIDATION = '1'
foreach ($profile in @('historical','native')) {
    $active = 0.0
    for ($round=1; $active -lt 60; $round++) {
        if ($round -gt 20) { throw "$profile did not reach 60 active seconds" }
        $arguments = @('--no-mouse','--resolution','960x540','--fps','60','--seconds','12')
        $binary = $isolatedExe
        $working = $isolated
        if ($profile -eq 'historical') {
            $arguments += @('--native','--gunplay-preview','--hostility-preview','--combat-intelligence-preview',"`"$lab`"")
            $binary = $exe
            $working = $env:RUNNER_TEMP
        }
        if ($profile -eq 'native') {
            $arguments += '--native-core-preview'
            if ($round -eq 1) { $env:AW_SDL_CAPTURES = $evidence }
            else { Remove-Item Env:AW_SDL_CAPTURES -ErrorAction SilentlyContinue }
        }
        $log = "$evidence/$profile-round-$round.txt"
        $process = Start-Process -FilePath $binary -ArgumentList $arguments -WorkingDirectory $working -WindowStyle Hidden -RedirectStandardError $log -PassThru
        $peak = 0L
        while (!$process.WaitForExit(250)) {
            try { $process.Refresh(); $peak = [Math]::Max($peak, $process.PeakWorkingSet64) }
            catch [InvalidOperationException] { if (!$process.HasExited) { throw } }
        }
        if ($process.ExitCode -ne 0) { throw "$profile round $round failed: $($process.ExitCode)" }
        $metrics = Get-Content $log -Raw
        if ($metrics -notmatch 'active_seconds=([0-9]+\.[0-9]+)') { throw "$profile has no active duration" }
        $active += [double]::Parse($Matches[1], [Globalization.CultureInfo]::InvariantCulture)
        "peak_working_set_bytes_sampled=$peak" | Add-Content $log
    }
}
