# Verify the project using a single dependency resolution. Record a full transcript.
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'Install Rust stable MSVC and Visual Studio C++ Build Tools first.' }
function Invoke-Cargo { & cargo @args; if ($LASTEXITCODE -ne 0) { throw "cargo failed: $args" } }
Start-Transcript -Path (Join-Path (Get-Location) 'build-errors.txt') -Force
try {
    & rustc --version
    & cargo --version
    if (-not (Test-Path -LiteralPath Cargo.lock)) { Invoke-Cargo generate-lockfile }
    Invoke-Cargo check --workspace --all-targets --locked
    Invoke-Cargo test --workspace --locked
    Invoke-Cargo build --release -p screen-studio --locked
} finally { Stop-Transcript | Out-Null }
