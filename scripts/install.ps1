# Install the built screensavers.
#
# WHERE THEY GO, AND WHY IT MATTERS
# ---------------------------------
# The drop-down list in Windows' Screen Saver Settings is filled from the
# .scr files in C:\Windows\System32 - plus whichever screensaver is
# currently selected, wherever that one lives. A .scr anywhere else works
# when selected but VANISHES FROM THE LIST as soon as you pick another.
#
#   -System    Copy the .scr files into C:\Windows\System32 so they are
#              always listed. Needs administrator rights: Windows will show
#              a UAC prompt. This is the mode to use for everyday use.
#
#   (default)  Copy them to C:\ProgramData\RetroSaver. No administrator
#              rights, but only the selected one shows in the list.
#
# Either way, extra files a screensaver loads at run time (audio) go to
# C:\ProgramData\RetroSaver, where the screensavers look for them.
#
# WHY NOT %LOCALAPPDATA%: when this script is run from inside a packaged
# (Microsoft Store style) app, Windows silently redirects everything written
# under AppData into that app's private folder. The script sees its files
# arrive; no other program does, so the screensaver ran silent. ProgramData
# is not redirected.
#
# After copying, Windows is asked to install the screensaver named by -Saver,
# the same as right-clicking a .scr and choosing "Install": it becomes the
# selected screensaver and the Screen Saver Settings dialog opens.
# Add -CopyOnly to skip that and leave the current selection alone.
#
# Usage:
#   powershell -File scripts\install.ps1 -System -Saver skyline
#   powershell -File scripts\install.ps1 -System -CopyOnly
#   powershell -File scripts\install.ps1 -Saver orions
#
# To uninstall: pick another screensaver, then delete RetroSaver*.scr from
# wherever they were installed and the C:\ProgramData\RetroSaver folder.

param(
    [string]$Saver = 'skyline',
    [switch]$System,
    [switch]$CopyOnly
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
. (Join-Path $PSScriptRoot 'savers.ps1')
$chosen = Get-Saver $Saver

$userDir = Join-Path $env:ProgramData 'RetroSaver'
$scrDir = if ($System) { Join-Path $env:WINDIR 'System32' } else { $userDir }
New-Item -ItemType Directory -Force $userDir | Out-Null

$scrFiles = @()
foreach ($s in $Savers.Values) {
    $built = Join-Path $root "dist\$($s.Scr)"
    if (-not (Test-Path $built)) { throw "Not built yet. Run scripts\build.ps1 first." }
    $scrFiles += $built
    # Audio and any other run-time files always go to the per-user folder.
    foreach ($extra in $s.Extras) {
        Copy-Item (Join-Path $root "dist\$(Split-Path -Leaf $extra)") $userDir -Force
    }
}

if ($System) {
    # Writing to System32 needs elevation. Run just the copy in an elevated
    # PowerShell (this is what raises the UAC prompt) and wait for it.
    $quoted = ($scrFiles | ForEach-Object { "'$_'" }) -join ','
    $copy = "Copy-Item -LiteralPath $quoted -Destination '$scrDir' -Force"
    $p = Start-Process powershell -Verb RunAs -Wait -PassThru -WindowStyle Hidden `
        -ArgumentList '-NoProfile', '-Command', $copy
    # Do not stop here if the copy reported a failure: the file check below
    # says exactly WHICH file did not arrive, which an exit code cannot.
    if ($p.ExitCode -ne 0) { Write-Warning "Elevated copy reported a failure (exit code $($p.ExitCode))." }

    # Remove earlier per-user copies so there is exactly one of each.
    foreach ($s in $Savers.Values) {
        Remove-Item (Join-Path $userDir $s.Scr) -Force -ErrorAction SilentlyContinue
    }
}
else {
    Copy-Item $scrFiles $scrDir -Force
}

# ---- FILE CHECK -------------------------------------------------------------
# "The copy command ran" is not the same as "the right file is there". A .scr
# that is running (for example in the preview pane of an open Screen Saver
# Settings dialog) is locked, and the copy over it fails while an older copy
# stays in place - so merely testing that the file EXISTS would pass.
# Instead, compare every installed file with the one that was built, by
# SHA-256 hash, and list each one with its full path.
$problems = 0
Write-Host ""
Write-Host "File check (installed copy compared with dist\):"
foreach ($s in $Savers.Values) {
    # Each screensaver's .scr, then the run-time files it loads.
    $expected = @(@{ Name = $s.Scr; Dir = $scrDir })
    foreach ($extra in $s.Extras) {
        $expected += @{ Name = (Split-Path -Leaf $extra); Dir = $userDir }
    }
    foreach ($e in $expected) {
        $built = Join-Path $root "dist\$($e.Name)"
        $installed = Join-Path $e.Dir $e.Name
        if (-not (Test-Path -LiteralPath $installed)) {
            $state = 'MISSING'
        }
        elseif ((Get-FileHash -LiteralPath $installed).Hash -ne (Get-FileHash -LiteralPath $built).Hash) {
            $state = 'OUT OF DATE'
        }
        else {
            $state = 'ok'
        }
        if ($state -ne 'ok') { $problems++ }
        $size = if ($state -eq 'MISSING') { '' } else { '{0:N0} bytes' -f (Get-Item -LiteralPath $installed).Length }
        Write-Host ("  {0,-11} {1}  {2}" -f $state, $installed, $size)
    }
}
Write-Host ""

if ($problems -gt 0) {
    # The usual cause of an OUT OF DATE .scr is that it is running right now.
    $running = Get-Process | Where-Object { $_.Path -like '*\RetroSaver*.scr' }
    foreach ($r in $running) {
        Write-Warning "$($r.Path) is running (process $($r.Id)) and locks its file. Close Screen Saver Settings, or end that process, then install again."
    }
    throw "$problems file(s) are missing or out of date - see the file check above."
}
Write-Host "All files installed and verified. Screensavers are in $scrDir"

if ($CopyOnly) {
    Write-Host "Selected screensaver unchanged"
    return
}

Write-Host "Selecting $($chosen.Scr)"
rundll32.exe desk.cpl,InstallScreenSaver (Join-Path $scrDir $chosen.Scr)
