# Test the built installer for real: install, check, uninstall, check,
# install again, check.
#
# Usage:
#   powershell -File scripts\test-installer.ps1 [-Installer <path to RetroSaver-Setup-x.y.z.exe>]
#
# Without -Installer it uses the one for the version in Cargo.toml, in
# installer\Output\ (build it with scripts\make-installer.ps1).
#
# WHAT IT DOES TO THIS COMPUTER
#   It runs the installer silently, which needs administrator rights:
#   Windows shows one approval prompt, for the whole test. It then runs the
#   uninstaller, and the installer once more, so the test ends with the
#   screensavers INSTALLED, whatever was there before. Your choice of
#   screensaver in Screen Saver Settings is not changed. Close Screen Saver
#   Settings first: its preview keeps the selected .scr open, and a file
#   that is open cannot be replaced.
#
# WHAT IT CHECKS
#   After each install: every .scr in dist\ is in System32 and every data
#   and audio file is in C:\ProgramData\RetroSaver, byte for byte (SHA-256);
#   the licence, notices and README are in Program Files\RetroSaver; Windows
#   lists the right version under installed programs.
#   After the uninstall: all of that is gone.
#   The first install tests upgrading over whatever was installed; the
#   second, after the uninstall, tests a clean install.
#
# The result is printed and kept in target\installer-test\result.txt, with
# Inno Setup's own logs beside it. Exit code 0 means every check passed.

param(
    [string]$Installer,
    # Set when the script has restarted itself with administrator rights.
    [switch]$Elevated
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$version = (Select-String -Path (Join-Path $root 'Cargo.toml') -Pattern '^version\s*=\s*"([^"]+)"').Matches[0].Groups[1].Value
if (-not $Installer) { $Installer = Join-Path $root "installer\Output\RetroSaver-Setup-$version.exe" }
if (-not (Test-Path $Installer)) { throw "No installer at $Installer. Build it: powershell -File scripts\make-installer.ps1" }
$Installer = (Resolve-Path $Installer).Path

$outDir = Join-Path $root 'target\installer-test'
$result = Join-Path $outDir 'result.txt'

# Installing into System32 needs administrator rights. Ask for them once,
# by running this same script again elevated, and wait for it; then show
# what it wrote. (An elevated program's output does not come back to the
# window that started it, which is why the result goes through a file.)
$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    if ($Elevated) { throw "Still not an administrator after asking." }
    New-Item -ItemType Directory -Force $outDir | Out-Null
    Remove-Item $result -ErrorAction SilentlyContinue
    $shell = (Get-Process -Id $PID).Path
    $p = Start-Process $shell -Verb RunAs -Wait -PassThru -WindowStyle Hidden -ArgumentList @(
        '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$PSCommandPath`"", '-Installer', "`"$Installer`"", '-Elevated')
    if (Test-Path $result) { Get-Content $result } else { Write-Host "The elevated run wrote no result (exit code $($p.ExitCode))." }
    exit $p.ExitCode
}

New-Item -ItemType Directory -Force $outDir | Out-Null
$script:failures = 0
$lines = New-Object System.Collections.Generic.List[string]
function Say([string]$text) { $lines.Add($text); Set-Content -Path $result -Value $lines -Encoding utf8 }
function Check([bool]$ok, [string]$what) {
    if (-not $ok) { $script:failures++ }
    Say ("  {0}  {1}" -f $(if ($ok) { 'ok  ' } else { 'FAIL' }), $what)
}

$sys = Join-Path $env:WINDIR 'System32'
$data = Join-Path $env:ProgramData 'RetroSaver'
$app = Join-Path $env:ProgramFiles 'RetroSaver'
$dist = Join-Path $root 'dist'
$uninstallKey = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*'
function Get-Entry { Get-ItemProperty $uninstallKey -ErrorAction SilentlyContinue | Where-Object DisplayName -like 'RetroSaver*' | Select-Object -First 1 }
function Get-Selected { (Get-ItemProperty 'HKCU:\Control Panel\Desktop' -ErrorAction SilentlyContinue).'SCRNSAVE.EXE' }
function Same([string]$a, [string]$b) { (Test-Path $a) -and (Test-Path $b) -and ((Get-FileHash $a).Hash -eq (Get-FileHash $b).Hash) }

function Install-AndCheck([string]$name) {
    Say ""
    Say "== $name"
    $log = Join-Path $outDir ("install-{0}.log" -f ($name -replace '\W+', '-').ToLower())
    $p = Start-Process $Installer -Wait -PassThru -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=`"$log`""
    Check ($p.ExitCode -eq 0) "the installer finished with exit code $($p.ExitCode) (log: $log)"
    foreach ($f in Get-ChildItem $dist -File) {
        $where = if ($f.Extension -eq '.scr') { $sys } else { $data }
        Check (Same $f.FullName (Join-Path $where $f.Name)) "$(Join-Path $where $f.Name) is the built file"
    }
    foreach ($doc in 'LICENSE.txt', 'THIRD-PARTY-LICENSES.txt', 'README.txt') {
        Check (Test-Path (Join-Path $app $doc)) "$(Join-Path $app $doc) is there"
    }
    Check (Same (Join-Path $root 'README.md') (Join-Path $app 'README.txt')) "the installed README is this version's"
    $entry = Get-Entry
    Check ($null -ne $entry -and $entry.DisplayVersion -eq $version) "Windows lists RetroSaver $version (found: $($entry.DisplayVersion))"
    Check ((Get-Selected) -eq $script:selectedBefore) "the selected screensaver is unchanged ($(Get-Selected))"
}

Say "RetroSaver installer test, $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')"
Say "Installer: $Installer"
Say ("SHA-256:   {0}" -f (Get-FileHash $Installer).Hash.ToLower())
Say ("Size:      {0:N1} MB" -f ((Get-Item $Installer).Length / 1MB))
$before = Get-Entry
Say ("Installed before the test: {0}" -f $(if ($before) { "RetroSaver $($before.DisplayVersion)" } else { 'nothing' }))
$script:selectedBefore = Get-Selected
Say "Selected screensaver before the test: $script:selectedBefore"

try {
    Install-AndCheck "Install over what was there (upgrade)"

    Say ""
    Say "== Uninstall"
    $uninstaller = Join-Path $app 'unins000.exe'
    Check (Test-Path $uninstaller) "$uninstaller is there"
    if (Test-Path $uninstaller) {
        $ulog = Join-Path $outDir 'uninstall.log'
        Start-Process $uninstaller -Wait -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=`"$ulog`""
        # The uninstaller hands over to a copy of itself and returns at
        # once, so wait for the folder to go (up to a minute).
        for ($i = 0; $i -lt 60 -and (Test-Path $app); $i++) { Start-Sleep -Seconds 1 }
        Start-Sleep -Seconds 2
        Check (-not (Test-Path $app)) "$app is gone"
        Check (-not (Test-Path $data)) "$data is gone"
        $left = @(Get-ChildItem $sys -Filter 'RetroSaver*.scr' -ErrorAction SilentlyContinue)
        Check ($left.Count -eq 0) "no RetroSaver .scr left in $sys (found $($left.Count))"
        Check ($null -eq (Get-Entry)) "Windows no longer lists RetroSaver"
    }

    Install-AndCheck "Install on a clean computer"
}
catch {
    $script:failures++
    Say "  FAIL  the test stopped: $($_.Exception.Message)"
}

Say ""
Say $(if ($script:failures -eq 0) { "RESULT: every check passed." } else { "RESULT: $script:failures check(s) FAILED." })
exit $script:failures
