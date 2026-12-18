$ErrorActionPreference = "Stop"
$manifest = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
$ver = ($manifest.packages | Where-Object name -eq 'youtube-rs').version
if (-not $ver) { throw "Missing package version" }
$stage = "dist\stage"
New-Item -ItemType Directory -Force -Path $stage | Out-Null
Copy-Item "target\release\youtube-rs.exe" $stage
Copy-Item "$env:MPV_LIB_DIR\libmpv-2.dll" $stage
Copy-Item LICENSE,THIRD_PARTY.md,dist/THIRD_PARTY.txt $stage
New-Item -ItemType File -Path "$stage\portable.txt" -Force
Compress-Archive -Path "$stage\youtube-rs.exe","$stage\libmpv-2.dll","$stage\LICENSE","$stage\THIRD_PARTY.md","$stage\THIRD_PARTY.txt","$stage\portable.txt" -DestinationPath "youtube-rs-windows-x86_64.zip" -Force

$makensis = "${env:ProgramFiles(x86)}\NSIS\makensis.exe"
if (-not (Test-Path $makensis)) { $makensis = "makensis.exe" }
& $makensis "/DVERSION=$ver" "/DSTAGE_DIR=..\..\dist\stage" "packaging\windows\installer.nsi"
if ($LASTEXITCODE -ne 0) { throw "makensis failed with exit code $LASTEXITCODE" }
