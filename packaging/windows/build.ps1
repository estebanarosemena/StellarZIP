<#
  Builds StellarZIP's Windows packages into dist\ :
    StellarZIP-<version>-windows-x64-setup.exe      the installer (Inno Setup 6)
    StellarZIP-<version>-windows-x64-portable.zip   the program alone: settings stay in a StellarZIP-data folder beside it
    SHA256SUMS.txt
  Needs Rust (cargo) and Inno Setup 6. Run from anywhere:  pwsh packaging\windows\build.ps1
  -SkipBuild uses the target\release\stellarzip.exe that is already there.
#>
param([switch]$SkipBuild)
$ErrorActionPreference = "Stop"
$root = Resolve-Path (Join-Path $PSScriptRoot "..\..")
Set-Location $root

$version = (Select-String -Path "Cargo.toml" -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
Write-Host "StellarZIP $version"

if (-not $SkipBuild) {
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
}
$exe = Join-Path $root "target\release\stellarzip.exe"
if (-not (Test-Path $exe)) { throw "missing $exe" }

$dist = Join-Path $root "dist"
New-Item -ItemType Directory -Force $dist | Out-Null

# --- the installer
$iscc = @(
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw "Inno Setup 6 is not installed (https://jrsoftware.org/isinfo.php)" }
& $iscc "/DSZ_VERSION=$version" (Join-Path $PSScriptRoot "stellarzip.iss")
if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed" }

# --- the portable zip: the program, and an empty file called "portable" that keeps its settings beside it
$stage = Join-Path $dist "StellarZIP-portable"
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory $stage | Out-Null
Copy-Item $exe $stage
Copy-Item "LICENSE", "README.md", "PRIVACY.md" $stage
New-Item -ItemType File (Join-Path $stage "portable") | Out-Null
Set-Content (Join-Path $stage "READ ME FIRST.txt") @"
StellarZIP $version, portable.

Run stellarzip.exe from anywhere, including a USB stick. Nothing is installed and nothing is written to the registry:
the settings are kept in the StellarZIP-data folder that appears next to the program (because of the empty file
called "portable"). Delete the folder and the program and nothing is left behind.

To open archives with it, drag them onto stellarzip.exe, or use "Open with".
https://github.com/estebanarosemena/StellarZIP
"@
$zip = Join-Path $dist "StellarZIP-$version-windows-x64-portable.zip"
Remove-Item $zip -Force -ErrorAction SilentlyContinue
Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip
Remove-Item $stage -Recurse -Force

# --- checksums
$setup = Join-Path $dist "StellarZIP-$version-windows-x64-setup.exe"
$sums = foreach ($f in $setup, $zip) { "{0}  {1}" -f (Get-FileHash $f -Algorithm SHA256).Hash.ToLower(), (Split-Path $f -Leaf) }
Set-Content (Join-Path $dist "SHA256SUMS.txt") $sums
$sums | ForEach-Object { Write-Host $_ }
Write-Host "Done: $dist"
