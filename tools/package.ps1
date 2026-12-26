# Build the download: dist\DeerHunterIIHD.zip, with the installer and the mod. It has no file of the
# original game, which the installer takes from the player's own copy. Deer is the folder that
# tools/deer-model makes.
param([string]$Deer = $env:DH2_DEER)
$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot)
if (-not $Deer -or -not (Test-Path "$Deer\deer.bin")) { throw "Where is the deer? Give its folder with -Deer or DH2_DEER." }
# A folder of its own, because these flags would make everything build again. The first flag puts
# the C++ runtime into the program, the others keep the paths of this computer out of it.
$target = "$PWD\target\package"
$sep = [string][char]0x1f
$env:CARGO_ENCODED_RUSTFLAGS = @("-Ctarget-feature=+crt-static", "--remap-path-prefix=$PWD=dh2", "--remap-path-prefix=$env:USERPROFILE=~") -join $sep
$env:CARGO_TARGET_DIR = $target
# Errors only: progress on stderr would stop the script.
$ErrorActionPreference = "Continue"
cargo build --release -p dh2-hunt -p dh2-extract --target x86_64-pc-windows-msvc 2>&1 | ForEach-Object { "$_" } | Select-String -Pattern "^error" -Context 0, 8 | ForEach-Object { "$_" }
if ($LASTEXITCODE -ne 0) { throw "build failed" }
$ErrorActionPreference = "Stop"

$name = "Deer Hunter II HD"
$zip = "dist\DeerHunterIIHD.zip"
$out = "dist\$name"
Remove-Item $out, $zip -Recurse -Force -ErrorAction SilentlyContinue
# What the installer copies is in "game".
$game = "$out\files\game"
New-Item -ItemType Directory -Force $game | Out-Null
Copy-Item "installer\Install Deer Hunter II HD.bat", "installer\How to install.txt" $out
Copy-Item installer\install.ps1, "$target\x86_64-pc-windows-msvc\release\dh2-extract.exe" "$out\files"
Copy-Item "$target\x86_64-pc-windows-msvc\release\dh2-hunt.exe" "$game\Deer Hunter II.exe"
Copy-Item "tools\package\Read me.txt" $game
Copy-Item assets "$game\assets" -Recurse
Copy-Item $Deer "$game\deer" -Recurse
python tools\package\sounds.py "$game\assets"
if ($LASTEXITCODE -ne 0) { throw "the sounds weren't packed" }
$licences = python tools\package\licences.py
if ($LASTEXITCODE -ne 0) { throw "no licences" }
[IO.File]::WriteAllText("$PWD\$game\Credits and licences.txt", ([IO.File]::ReadAllText("$PWD\tools\package\Credits.txt") + ($licences -join "`r`n")))
# Windows' own one: the tar of Git would make something else that is only called .zip.
& "$env:SystemRoot\System32\tar.exe" -a -c -f $zip -C dist $name
if ($LASTEXITCODE -ne 0 -or [char[]](Get-Content $zip -Encoding Byte -TotalCount 2) -join "" -ne "PK") { throw "no zip file was made" }
python tools\package\check.py $out
if ($LASTEXITCODE -ne 0) { throw "the package is not fit to share" }
"$zip  $([math]::Round((Get-Item $zip).Length / 1MB)) MB"
