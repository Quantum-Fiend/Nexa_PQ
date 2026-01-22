# NEXA-PQ Setup & Build Script

Write-Host "🔐 NEXA-PQ: Initializing Production Build..." -ForegroundColor Cyan

# Check for Cargo
if (!(Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "❌ Error: Rust toolchain (cargo) not found. Please install it from https://rustup.rs/" -ForegroundColor Red
    exit 1
}

Write-Host "🚀 Building workspace in release mode..." -ForegroundColor Yellow
cargo build --release --workspace

if ($LASTEXITCODE -eq 0) {
    Write-Host "✅ Build Complete!" -ForegroundColor Green
    Write-Host "-------------------------------------------"
    Write-Host "Binary location: ./target/release/nexa-pq-cli.exe"
    Write-Host "Documentation: README.md"
    Write-Host "Security Policy: SECURITY.md"
    Write-Host "-------------------------------------------"
} else {
    Write-Host "❌ Build failed. Please check the logs above." -ForegroundColor Red
}
