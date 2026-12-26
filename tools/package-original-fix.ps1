# Build dist\DeerHunterII.zip, the first version of the mod, which only makes the original run on Windows 10 and 11: the installer and the mod, no game files.
$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot)
# No paths of this computer in the file that is shared.
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=~"
$ErrorActionPreference = "Continue"
cargo build --release 2>&1 | ForEach-Object { "$_" } | Select-String -Pattern "^error" | ForEach-Object { "$_" }
if ($LASTEXITCODE -ne 0) { throw "build failed" }
$ErrorActionPreference = "Stop"
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "target" }
$out = "dist\Deer Hunter II"
Remove-Item dist -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force "$out\files" | Out-Null
Copy-Item "installer\original-fix\Install Deer Hunter II.bat", "installer\original-fix\How to install.txt" $out
Copy-Item installer\original-fix\install.ps1, "$target\i686-pc-windows-msvc\release\ddraw.dll" "$out\files"
tar -a -c -f dist\DeerHunterII.zip -C dist "Deer Hunter II"
"dist\DeerHunterII.zip  $([math]::Round((Get-Item dist\DeerHunterII.zip).Length / 1KB)) KB"
