<#
 Builds the Microsoft Store package (.msix) from the Store build of the Windows app.
 The three values from the Partner Center are read from environment variables, so they never enter the repository:
   STORE_IDENTITY_NAME, STORE_PUBLISHER, STORE_PUBLISHER_DISPLAY
 Run it from the repository root, for example: with-secrets STORE_IDENTITY_NAME STORE_PUBLISHER STORE_PUBLISHER_DISPLAY -- pwsh store\build-msix.ps1 -Exe <store exe>
 The Store signs the package itself, so no certificate is needed here.
 The package version must not start with 0 and must end with .0 (Store rule), so 1.0.16 becomes 1.0.16.0.
#>
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [string]$Version = "1.0.16.0",
    [string]$Out = "dist\Almighty24-1.0.16-store.msix",
    [string]$MakeAppx = ""
)
$ErrorActionPreference = "Stop"
foreach ($n in "STORE_IDENTITY_NAME", "STORE_PUBLISHER", "STORE_PUBLISHER_DISPLAY") {
    if (-not [Environment]::GetEnvironmentVariable($n)) { throw "Missing $n." }
}
if (-not $MakeAppx) {
    $found = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" -ErrorAction SilentlyContinue | Sort-Object FullName -Descending | Select-Object -First 1
    if (-not $found) { throw "makeappx.exe not found. Pass -MakeAppx with its path." }
    $MakeAppx = $found.FullName
}
$stage = Join-Path ([IO.Path]::GetTempPath()) "a24-msix"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory $stage | Out-Null
Copy-Item $Exe (Join-Path $stage "Almighty24.exe")
Copy-Item "store\assets" (Join-Path $stage "Assets") -Recurse
$text = Get-Content "store\AppxManifest.template.xml" -Raw -Encoding UTF8
$esc = { param($v) [Security.SecurityElement]::Escape($v) }
$text = $text.Replace("{{IDENTITY_NAME}}", (& $esc $env:STORE_IDENTITY_NAME)).Replace("{{PUBLISHER}}", (& $esc $env:STORE_PUBLISHER)).Replace("{{PUBLISHER_DISPLAY}}", (& $esc $env:STORE_PUBLISHER_DISPLAY)).Replace("{{VERSION}}", $Version)
[IO.File]::WriteAllText((Join-Path $stage "AppxManifest.xml"), $text, (New-Object Text.UTF8Encoding($false)))
New-Item -ItemType Directory (Split-Path $Out) -Force | Out-Null
& $MakeAppx pack /d $stage /p $Out /o
if ($LASTEXITCODE -ne 0) { throw "makeappx failed." }
Remove-Item $stage -Recurse -Force
Write-Host "Built $Out"
