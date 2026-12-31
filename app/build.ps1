$ErrorActionPreference = 'Stop'
Push-Location "$PSScriptRoot\hook"
try {
    cargo build --release --locked
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
    New-Item -ItemType Directory -Force "$PSScriptRoot\assets" | Out-Null
    Copy-Item 'target\release\codex-hook.exe' "$PSScriptRoot\assets\codex-hook.exe" -Force
    Set-Location $PSScriptRoot
    cargo build --release --locked
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
    Copy-Item 'target\release\Klaybou.exe' "$PSScriptRoot\..\Klaybou.exe" -Force
} finally { Pop-Location }
Write-Output "OK : Klaybou.exe"
