# Deer Hunter II installer. Started by "Install Deer Hunter II.bat": drop your CD, disc image
# (.iso), "Deer Hunter 2.exe" or game folder on that file, or double-click it to look for the
# CD or pick a file.
# Does what the original "Full Install" does (which no longer runs on Windows 10 and 11), adds
# the mod, and makes the icons. Changes nothing on the CD.
param([string]$Source = "", [string]$Dest = "", [switch]$Quiet, [switch]$NoIcons)
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Windows.Forms
[System.Windows.Forms.Application]::EnableVisualStyles()
$files = $PSScriptRoot
$title = "Deer Hunter II"
$exe = "Deer Hunter 2.exe"
# SHA-1 of the EXE on the 1998 US disc that the mod is made for.
$expected = "585551228a91d5a9168987a0d8ecfe3623861a3d"
if (-not $Dest) { $Dest = Join-Path $env:USERPROFILE "Deer Hunter II" }

function Say([string]$text, [string]$icon = "Information", [string]$buttons = "OK") {
    if ($Quiet) { Write-Host $text; return "Yes" }
    return [string][System.Windows.Forms.MessageBox]::Show($text, $title, $buttons, $icon)
}
function Fail([string]$text) { Say $text "Error" | Out-Null; exit 1 }

$mounted = $null
try {
    # 1. Where the game is.
    if (-not $Source) {
        foreach ($d in (Get-CimInstance Win32_LogicalDisk -Filter "DriveType=5" -ErrorAction SilentlyContinue)) {
            if (Test-Path "$($d.DeviceID)\$exe") { $Source = "$($d.DeviceID)\"; break }
        }
    }
    if (-not $Source) {
        Say ("Please show me your copy of Deer Hunter II.`n`nIn the next window, choose the disc image (an .iso file), or " +
             "'$exe' on the CD.") | Out-Null
        $dlg = New-Object System.Windows.Forms.OpenFileDialog
        $dlg.Title = "Choose your Deer Hunter II disc image or $exe"
        $dlg.Filter = "Deer Hunter II disc or game (*.iso;$exe)|*.iso;$exe|All files (*.*)|*.*"
        if ($dlg.ShowDialog() -ne "OK") { exit 1 }
        $Source = $dlg.FileName
    }
    if (-not (Test-Path -LiteralPath $Source)) { Fail "I can't find this file or folder:`n$Source" }
    $Source = (Resolve-Path -LiteralPath $Source).ProviderPath
    # A folder with the disc image in it.
    if ((Test-Path -LiteralPath $Source -PathType Container) -and -not (Test-Path -LiteralPath (Join-Path $Source $exe))) {
        $img = Get-ChildItem -LiteralPath $Source -Filter *.iso -File -Recurse -Depth 1 | Select-Object -First 1
        if ($img) { $Source = $img.FullName }
    }
    $ext = [IO.Path]::GetExtension($Source).ToLower()
    if ($ext -eq ".iso") {
        $img = Get-DiskImage -ImagePath $Source
        if (-not $img.Attached) { $mounted = $Source; $img = Mount-DiskImage -ImagePath $Source -PassThru }
        $Source = (Get-Volume -DiskImage $img).DriveLetter + ":\"
    } elseif ($ext -eq ".exe") { $Source = Split-Path $Source }

    # 2. Is it the right one?
    if (-not (Test-Path -LiteralPath (Join-Path $Source $exe))) { Fail "I couldn't find the Deer Hunter II game files there." }
    $sha = (Get-FileHash -LiteralPath (Join-Path $Source $exe) -Algorithm SHA1).Hash.ToLower()
    if ($sha -ne $expected) { Fail "This is a different version of Deer Hunter II. The mod only works with the 1998 US release." }
    foreach ($f in "DH2.cat", "Graphics", "Resources", "Sound") {
        if (-not (Test-Path -LiteralPath (Join-Path $Source $f))) { Fail "The game files are incomplete: $f is missing." }
    }

    # 3. Copy the game, laid out as the original installer does, and the mod.
    if (Test-Path -LiteralPath (Join-Path $Dest $exe)) {
        if ((Say "Deer Hunter II is already installed in`n$Dest`n`nUpdate it? Your hunters and settings are kept." "Question" "YesNo") -ne "Yes") { exit 1 }
        Get-Process "Deer Hunter 2" -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$Dest\*" } | Stop-Process -Force
    }
    New-Item -ItemType Directory -Force $Dest | Out-Null
    foreach ($d in "Graphics", "Resources", "Sound") {
        Copy-Item -LiteralPath (Join-Path $Source $d) $Dest -Recurse -Force
    }
    # An installed game has the maps and the help in its main folder. An installed copy has no
    # Maps or Help folder to copy from.
    $flat = @(Get-ChildItem -LiteralPath $Source -File | Where-Object {
        $_.Name -in $exe, "DH2Config.exe", "DH2.cat", "splash.bmp", "splash.wav", "main.bmp", "license.txt", "readme.txt" -or
        $_.Extension -in ".adf", ".gmx", ".hlp", ".cnt" })
    foreach ($d in "Maps", "Help") {
        if (Test-Path -LiteralPath (Join-Path $Source $d)) { $flat += Get-ChildItem -LiteralPath (Join-Path $Source $d) -File }
    }
    $flat | ForEach-Object { Copy-Item -LiteralPath $_.FullName $Dest -Force }
    foreach ($f in "Dh2.cfg", "Hunter.cfg") {
        $from = Join-Path $Source $f
        if ((Test-Path -LiteralPath $from) -and -not (Test-Path -LiteralPath (Join-Path $Dest $f))) { Copy-Item -LiteralPath $from $Dest }
    }
    Copy-Item -LiteralPath "$files\ddraw.dll" $Dest -Force
    # Files copied from a CD are read-only.
    Get-ChildItem -LiteralPath $Dest -Recurse -File | Where-Object IsReadOnly | ForEach-Object { $_.IsReadOnly = $false }
    Unblock-File -LiteralPath (Join-Path $Dest "ddraw.dll") -ErrorAction SilentlyContinue

    # 4. Icons.
    if (-not $NoIcons) {
        $sh = New-Object -ComObject WScript.Shell
        foreach ($p in [Environment]::GetFolderPath("Desktop"), [Environment]::GetFolderPath("Programs")) {
            $lnk = $sh.CreateShortcut((Join-Path $p "Deer Hunter II.lnk"))
            $lnk.TargetPath = Join-Path $Dest $exe
            $lnk.WorkingDirectory = $Dest
            $lnk.IconLocation = (Join-Path $Dest $exe) + ",0"
            $lnk.Save()
        }
    }
    $msg = "Deer Hunter II is installed.`n`nStart it with the 'Deer Hunter II' icon on your desktop or in the Start menu.`n`n" +
           "Ctrl+Shift+F12 closes the game at any time.`n`nPlay now?"
    if ((Say $msg "Information" "YesNo") -eq "Yes" -and -not $Quiet) {
        Start-Process -FilePath (Join-Path $Dest $exe) -WorkingDirectory $Dest
    }
} catch {
    Fail ("Something went wrong:`n`n" + $_.Exception.Message)
} finally {
    if ($mounted) { Dismount-DiskImage -ImagePath $mounted -ErrorAction SilentlyContinue | Out-Null }
}
