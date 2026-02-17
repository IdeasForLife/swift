# Swift HTTP Tester - Cross-platform Build Script for Windows

Write-Host "Building Swift HTTP Tester for multiple platforms..." -ForegroundColor Cyan
Write-Host ""

# Create output directory
New-Item -ItemType Directory -Force -Path dist | Out-Null

# Build for Windows x64
Write-Host "Building for Windows (x86_64)..." -ForegroundColor Cyan
cargo build --release --target x86_64-pc-windows-msvc
Copy-Item target\x86_64-pc-windows-msvc\release\swift.exe dist\swift-windows-x64.exe
Write-Host "✓ Done: dist\swift-windows-x64.exe" -ForegroundColor Green
Write-Host ""

Write-Host "Build complete!" -ForegroundColor Green
Write-Host "Binary is in the 'dist' directory:"
Get-ChildItem dist/ | Format-Table Name, Length
