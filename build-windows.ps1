# Run from a PowerShell session with Rust stable and the MSVC x64 toolchain.
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
$oldLib = $env:LIB
$oldTarget = $env:CARGO_TARGET_DIR
try {
    $env:CARGO_TARGET_DIR = Join-Path $PSScriptRoot 'target'
    New-Item -ItemType Directory -Force -Path target | Out-Null
    $archive = Join-Path $PSScriptRoot 'target/SDL2-devel.zip'
    $url = 'https://github.com/libsdl-org/SDL/releases/download/release-2.32.10/SDL2-devel-2.32.10-VC.zip'
    if (!(Test-Path -LiteralPath $archive)) {
        Invoke-WebRequest -Uri $url -OutFile $archive
    }
    if ((Get-FileHash -LiteralPath $archive).Hash -ne 'AF347939395A58B365846AAEA27391E69F9EC9D4DD650D6AC40802159B418A6E') {
        throw 'SDL archive hash mismatch'
    }
    Expand-Archive -LiteralPath $archive -DestinationPath target/vendor -Force
    $dir = Join-Path $PSScriptRoot 'target/vendor/SDL2-2.32.10/lib/x64'
    $env:LIB = "$dir;$oldLib"
    New-Item -ItemType Directory -Force -Path target/release | Out-Null
    Copy-Item -LiteralPath (Join-Path $dir 'SDL2.dll') -Destination target/release/
    cargo test --release --locked
    if ($LASTEXITCODE) { throw 'Tests failed' }
    cargo build --release --locked
    if ($LASTEXITCODE) { throw 'Build failed' }
    Write-Output 'Run target/release/pawdeck.exe with SDL2.dll beside it.'
} finally {
    $env:LIB = $oldLib
    $env:CARGO_TARGET_DIR = $oldTarget
    Pop-Location
}
