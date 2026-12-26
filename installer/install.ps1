# Deer Hunter II HD installer. Started by "Install Deer Hunter II HD.bat": drop your Deer Hunter II
# CD, disc image (.iso, .bin or .cue), "Deer Hunter 2.exe" or game folder on that file, or
# double-click it to look for the CD or pick a file.
# Copies the game to %USERPROFILE%\Deer Hunter II HD\Original game, puts the mod beside it, and makes
# a "Deer Hunter II HD" icon on the desktop and in the Start menu. Changes nothing on the CD or in
# the folder that the game is taken from.
param([string]$Source = $env:DH2_SOURCE, [string]$Dest = "", [switch]$Quiet, [switch]$NoIcons)
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Windows.Forms
[System.Windows.Forms.Application]::EnableVisualStyles()
$files = $PSScriptRoot
$title = "Deer Hunter II HD"
$exe = "Deer Hunter 2.exe"
$mod = "Deer Hunter II.exe"
# SHA-1 of the EXE on the 1998 US disc, the only one that the mod was tried with.
$expected = "585551228a91d5a9168987a0d8ecfe3623861a3d"
if (-not $Dest) { $Dest = Join-Path $env:USERPROFILE $title }
$original = Join-Path $Dest "Original game"

function Say([string]$text, [string]$icon = "Information", [string]$buttons = "OK") {
    if ($Quiet) { Write-Host $text; return "Yes" }
    return [string][System.Windows.Forms.MessageBox]::Show($text, $title, $buttons, $icon)
}
function Fail([string]$text) { Say $text "Error" | Out-Null; exit 1 }
# What is missing in a folder with the game, laid out as on the CD or as installed.
function Missing([string]$dir) {
    foreach ($f in $exe, "DH2.cat", "Graphics", "Resources", "Sound") {
        if (-not (Test-Path -LiteralPath (Join-Path $dir $f))) { $f }
    }
    if (-not (Maps $dir)) { "the maps" }
}
function Maps([string]$dir) {
    foreach ($d in $dir, (Join-Path $dir "Maps")) {
        if (Test-Path -LiteralPath $d) { Get-ChildItem -LiteralPath $d -File | Where-Object Extension -eq ".gmx" }
    }
}

$tmp = $null
try {
    if (-not (Test-Path -LiteralPath "$files\game\$mod")) { Fail "A part of the download is missing. Please unzip all of it: right-click it and choose 'Extract All...'." }
    if (Test-Path -LiteralPath (Join-Path $Dest $exe)) { Fail "The original Deer Hunter II is in this folder, and the mod must not change it:`n$Dest" }

    # 1. Where the game is. An update has it already.
    $update = Test-Path -LiteralPath (Join-Path $Dest $mod)
    $have = -not (Missing $original)
    if (-not $Source -and -not $have) {
        foreach ($d in (Get-CimInstance Win32_LogicalDisk -Filter "DriveType=5" -ErrorAction SilentlyContinue)) {
            if (Test-Path "$($d.DeviceID)\$exe") { $Source = "$($d.DeviceID)\"; break }
        }
        if (-not $Source) {
            Say ("Please show me your copy of Deer Hunter II.`n`nIn the next window, choose one of these:`n" +
                 "  - the disc image (an .iso, .bin or .cue file), or`n" +
                 "  - '$exe' from the CD or from where the game is installed.") | Out-Null
            if ($Quiet) { exit 1 }
            $dlg = New-Object System.Windows.Forms.OpenFileDialog
            $dlg.Title = "Choose your Deer Hunter II disc image or $exe"
            $dlg.Filter = "Deer Hunter II disc or game (*.iso;*.bin;*.cue;$exe)|*.iso;*.bin;*.cue;$exe|All files (*.*)|*.*"
            if ($dlg.ShowDialog() -ne "OK") { exit 1 }
            $Source = $dlg.FileName
        }
    }
    if ($update) {
        if ((Say "Deer Hunter II HD is already installed in`n$Dest`n`nUpdate it? Your hunters, trophies and settings are kept." "Question" "YesNo") -ne "Yes") { exit 1 }
    }
    if (Get-Process | Where-Object { $_.Path -eq (Join-Path $Dest $mod) }) { Fail "Deer Hunter II HD is running. Please close it, then start this again." }

    # 2. Get to the folder with the game.
    if ($Source) {
        if (-not (Test-Path -LiteralPath $Source)) { Fail "I can't find this file or folder:`n$Source" }
        $Source = (Resolve-Path -LiteralPath $Source).ProviderPath
        # A folder with the disc image in it, or in a folder of it.
        if ((Test-Path -LiteralPath $Source -PathType Container) -and -not (Test-Path -LiteralPath (Join-Path $Source $exe))) {
            $img = Get-ChildItem -LiteralPath $Source -File -Recurse -Depth 1 | Where-Object { $_.Extension -in ".cue", ".bin", ".iso" } |
                Sort-Object { $_.Extension -ne ".cue" } | Select-Object -First 1
            if ($img) { $Source = $img.FullName }
        }
        $ext = [IO.Path]::GetExtension($Source).ToLower()
        if ($ext -eq ".cue") {
            $line = Get-Content -LiteralPath $Source | Where-Object { $_ -match '^\s*FILE\s+"(.+)"' } | Select-Object -First 1
            if (-not $line) { Fail "This .cue file doesn't name a disc image." }
            $null = $line -match '^\s*FILE\s+"(.+)"'
            $Source = Join-Path (Split-Path $Source) $Matches[1]
            if (-not (Test-Path -LiteralPath $Source)) { Fail "The .cue file points to a file that isn't there:`n$Source" }
            $ext = ".bin"
        }
        if ($ext -in ".bin", ".iso") {
            $tmp = Join-Path $env:TEMP ("DeerHunterIIHD-" + [guid]::NewGuid().ToString("N"))
            & "$files\dh2-extract.exe" $Source $tmp | Out-Null
            if ($LASTEXITCODE -ne 0) { Fail "I couldn't read this disc image. Is it the Deer Hunter II CD?" }
            $Source = $tmp
        } elseif ($ext -eq ".exe") { $Source = Split-Path $Source }

        # 3. Is it the right one?
        if (-not (Test-Path -LiteralPath (Join-Path $Source $exe))) { Fail "I couldn't find the Deer Hunter II game files there.`n`nChoose the disc image, the CD, or '$exe' in the folder where the game is installed." }
        $missing = @(Missing $Source)
        if ($missing) { Fail "The game files are incomplete. Missing: $($missing -join ', ').`n`nIf the game was installed so that it needs its CD, choose the CD instead." }
        $sha = (Get-FileHash -LiteralPath (Join-Path $Source $exe) -Algorithm SHA1).Hash.ToLower()
        if ($sha -ne $expected -and (Say "This is a different version of Deer Hunter II than the 1998 US release that the mod was made for. It may not work.`n`nInstall it anyway?" "Warning" "YesNo") -ne "Yes") { exit 1 }
    }

    # 4. Copy the game, laid out as the original installer does: with the maps in its main folder.
    New-Item -ItemType Directory -Force $Dest | Out-Null
    if ($Source -and $Source.TrimEnd("\") -ne $original) {
        # Only a whole one gets the right name.
        $part = "$original.part"
        if (Test-Path -LiteralPath $part) { Remove-Item -LiteralPath $part -Recurse -Force }
        New-Item -ItemType Directory $part | Out-Null
        foreach ($d in "Graphics", "Resources", "Sound") { Copy-Item -LiteralPath (Join-Path $Source $d) $part -Recurse -Force }
        $flat = @(Get-ChildItem -LiteralPath $Source -File | Where-Object { $_.Name -in $exe, "DH2.cat", "splash.bmp", "splash.wav", "license.txt", "readme.txt" -or $_.Extension -eq ".adf" })
        $flat += Maps $Source
        # The hunters of an installed copy come along. The ones on the CD are somebody's leftovers.
        if (Get-ChildItem -LiteralPath $Source -File | Where-Object Extension -eq ".gmx") { $flat += Get-ChildItem -LiteralPath $Source -File | Where-Object Name -eq "Hunter.cfg" }
        $flat | ForEach-Object { Copy-Item -LiteralPath $_.FullName $part -Force }
        # Files copied from a CD are read-only.
        Get-ChildItem -LiteralPath $part -Recurse -File | Where-Object IsReadOnly | ForEach-Object { $_.IsReadOnly = $false }
        if (Test-Path -LiteralPath $original) { Remove-Item -LiteralPath $original -Recurse -Force }
        Move-Item -LiteralPath $part $original
    }

    # 5. Copy the mod. Nothing of an older one may stay in these two folders.
    foreach ($d in "assets", "deer") {
        if (Test-Path -LiteralPath (Join-Path $Dest $d)) { Remove-Item -LiteralPath (Join-Path $Dest $d) -Recurse -Force }
    }
    Get-ChildItem -LiteralPath "$files\game" | ForEach-Object { Copy-Item -LiteralPath $_.FullName $Dest -Recurse -Force }
    Get-ChildItem -LiteralPath $Dest -Recurse -File | Unblock-File -ErrorAction SilentlyContinue

    # 6. Icons.
    if (-not $NoIcons) {
        $sh = New-Object -ComObject WScript.Shell
        foreach ($p in [Environment]::GetFolderPath("Desktop"), [Environment]::GetFolderPath("Programs")) {
            $lnk = $sh.CreateShortcut((Join-Path $p "$title.lnk"))
            $lnk.TargetPath = Join-Path $Dest $mod
            $lnk.WorkingDirectory = $Dest
            $lnk.IconLocation = (Join-Path $Dest $mod) + ",0"
            $lnk.Description = "Deer Hunter II with new graphics, sounds and places"
            $lnk.Save()
        }
    }
    $msg = "Deer Hunter II HD is installed.`n`nStart it with the '$title' icon on your desktop or in the Start menu.`n`n" +
           "F1 shows the keys during a hunt. The 1998 version is on the Settings page: 'Play the Original'.`n`nPlay now?"
    if ((Say $msg "Information" "YesNo") -eq "Yes" -and -not $Quiet) {
        Start-Process -FilePath (Join-Path $Dest $mod) -WorkingDirectory $Dest
    }
} catch {
    Fail ("Something went wrong:`n`n" + $_.Exception.Message)
} finally {
    if ($tmp -and (Test-Path -LiteralPath $tmp)) { Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue }
}
