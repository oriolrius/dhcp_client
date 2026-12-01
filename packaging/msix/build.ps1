# Build the MSIX for the Microsoft Store.
# Needs makeappx.exe (Windows SDK, or the Microsoft.Windows.SDK.BuildTools NuGet package).
#
#   .\build.ps1 -Exe ..\..\dist\dhcp-client-x86_64-windows.exe -Version 1.0.0
#
# Output: dhcp-client_<version>.0_x64.msix (unsigned: the Store signs it after certification).
param(
    [Parameter(Mandatory)] [string] $Exe,
    [Parameter(Mandatory)] [string] $Version,
    [string] $MakeAppx = 'makeappx.exe'
)
$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$stage = Join-Path $env:TEMP "dhcp-client-msix-$Version"
Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path $stage | Out-Null

Copy-Item $Exe (Join-Path $stage 'dhcp-client.exe')
Copy-Item -Recurse (Join-Path $here 'Assets') (Join-Path $stage 'Assets')
(Get-Content (Join-Path $here 'AppxManifest.xml') -Raw) `
    -replace '(?<=\s)Version="\d+\.\d+\.\d+\.\d+"', "Version=""$Version.0""" |
    Set-Content -Encoding UTF8 (Join-Path $stage 'AppxManifest.xml')

$out = Join-Path $here "dhcp-client_$Version.0_x64.msix"
& $MakeAppx pack /o /h SHA256 /d $stage /p $out
if ($LASTEXITCODE -ne 0) { throw "makeappx failed ($LASTEXITCODE)" }
Remove-Item -Recurse -Force $stage
"built $out"
