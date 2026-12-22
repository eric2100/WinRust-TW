$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    cargo build --release --locked --target-dir target
    if ($LASTEXITCODE) { throw 'Calendar build failed' }
    New-Item -ItemType Directory -Force ..\target\release | Out-Null
    Copy-Item target\release\almanac.exe ..\target\release\almanac.exe
} finally { Pop-Location }
