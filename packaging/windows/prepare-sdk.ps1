$ErrorActionPreference = "Stop"
$mpvDir = Join-Path (Get-Location) "target/mpv-20261210"
New-Item -ItemType Directory -Force -Path $mpvDir | Out-Null
$file = "mpv-dev-x86_64-20261210-git-afd386480c.7z"
$expected = "9f7cb0c52e4e1297aa5ab2e33fe59273b81646a8d93b9361042d8d4c875d3af5"
$archive = Join-Path $mpvDir $file
Invoke-WebRequest -Uri "https://github.com/shinchiro/mpv-winbuild-cmake/releases/download/20261210/$file" -OutFile $archive
if ((Get-FileHash $archive -Algorithm SHA256).Hash -ne $expected) { throw "mpv SDK checksum mismatch" }
7z x $archive "-o$mpvDir" -y | Out-Null
# Generate MSVC import library mpv.lib directly from libmpv-2.dll's export table
if ($LASTEXITCODE -ne 0) { throw "mpv extraction failed" }
$dll = Get-ChildItem -Path $mpvDir -Recurse -Filter "libmpv-2.dll" | Select-Object -First 1
if (-not $dll) { throw "Could not locate libmpv-2.dll in $mpvDir" }
if ((Get-FileHash $dll.FullName -Algorithm SHA256).Hash -ne "0cdea144d82472c0fa7b74e6184d30cbea123d2bcad9f4f8dec9bded4fccb62a") { throw "Unexpected libmpv DLL" }
if ($dll.DirectoryName -ne $mpvDir) { Copy-Item $dll.FullName (Join-Path $mpvDir "libmpv-2.dll") -Force }
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vsPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
$vcBin = Get-ChildItem -Path "$vsPath\VC\Tools\MSVC" -Recurse -Filter "lib.exe" |
  Where-Object { $_.FullName -match 'Hostx64\\x64\\lib\.exe$' } |
  Select-Object -First 1 | ForEach-Object { $_.DirectoryName }
if (-not $vcBin) { throw "Could not locate MSVC Hostx64\x64 tools" }
$exports = & "$vcBin\dumpbin.exe" /exports "$mpvDir\libmpv-2.dll" |
  ForEach-Object { if ($_ -match '^\s+\d+\s+[0-9A-Fa-f]+\s+[0-9A-Fa-f]+\s+(mpv_\w+)') { $Matches[1] } }
if ($exports.Count -lt 10) { throw "Expected mpv_* exports from libmpv-2.dll, found $($exports.Count)" }
$defPath = Join-Path $mpvDir "mpv.def"
@("LIBRARY libmpv-2.dll", "EXPORTS") + $exports | Set-Content -Path $defPath -Encoding ASCII
& "$vcBin\lib.exe" "/def:$defPath" "/out:$mpvDir\mpv.lib" "/machine:x64"
if ($LASTEXITCODE -ne 0) { throw "lib.exe failed with exit code $LASTEXITCODE" }
Write-Host "Generated mpv.lib with $($exports.Count) mpv_* exports"
$env:MPV_LIB_DIR = $mpvDir
$env:PATH = "$mpvDir;$env:PATH"
if ($env:GITHUB_ACTIONS -eq "true") {
    "MPV_LIB_DIR=$mpvDir" >> $env:GITHUB_ENV
    "$mpvDir" >> $env:GITHUB_PATH
}
