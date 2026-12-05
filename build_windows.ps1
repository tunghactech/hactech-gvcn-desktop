$ErrorActionPreference = "Stop"

Write-Host "=== HACTECH GVCN Desktop - Build Windows (.exe) ===" -ForegroundColor Cyan

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "Chưa cài đặt Rust/Cargo. Vui lòng cài đặt từ https://rustup.rs/ rồi chạy lại."
}

cargo build --release

$exePath = Join-Path $PSScriptRoot "target\release\hactech-gvcn-desktop.exe"
if (Test-Path $exePath) {
    $distDir = Join-Path $PSScriptRoot "dist"
    New-Item -ItemType Directory -Force -Path $distDir | Out-Null
    Copy-Item $exePath (Join-Path $distDir "HactechGVCN.exe") -Force
    Write-Host "Build thành công! File chạy độc lập tại: $distDir\HactechGVCN.exe" -ForegroundColor Green
} else {
    Write-Error "Không tìm thấy file biên dịch tại $exePath"
}
