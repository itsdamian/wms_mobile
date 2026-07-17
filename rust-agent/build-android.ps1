# Android Cross-Compilation Build Script (PowerShell)
# This script compiles the Rust agent for multiple Android architectures

$ErrorActionPreference = "Stop"

Write-Host "=== Android Rust Agent Build Script ===" -ForegroundColor Green

# Check if NDK is installed
if (-not $env:ANDROID_NDK_HOME) {
    Write-Host "Error: ANDROID_NDK_HOME is not set" -ForegroundColor Red
    Write-Host "Please set ANDROID_NDK_HOME to your Android NDK installation path"
    Write-Host "Example: `$env:ANDROID_NDK_HOME = 'C:\Android\ndk\26.1.10909125'"
    exit 1
}

if (-not (Test-Path $env:ANDROID_NDK_HOME)) {
    Write-Host "Error: ANDROID_NDK_HOME directory does not exist: $env:ANDROID_NDK_HOME" -ForegroundColor Red
    exit 1
}

Write-Host "Using Android NDK: $env:ANDROID_NDK_HOME" -ForegroundColor Green

# Add NDK toolchain to PATH
$ndkToolchain = Join-Path $env:ANDROID_NDK_HOME "toolchains\llvm\prebuilt\windows-x86_64\bin"
if (Test-Path $ndkToolchain) {
    $env:PATH = "$ndkToolchain;$env:PATH"
} else {
    Write-Host "Warning: NDK toolchain not found at $ndkToolchain" -ForegroundColor Yellow
}

# Define target architectures
$targets = @(
    "aarch64-linux-android",
    "armv7-linux-androideabi"
)

# Optional targets (uncomment if needed)
# $targets += "i686-linux-android"
# $targets += "x86_64-linux-android"

# Install Rust targets if not already installed
Write-Host "Installing Rust targets..." -ForegroundColor Yellow
foreach ($target in $targets) {
    Write-Host "Adding target: $target"
    rustup target add $target 2>$null
}

# Build for each target
Write-Host "Building for Android targets..." -ForegroundColor Yellow
foreach ($target in $targets) {
    Write-Host "Building for $target..." -ForegroundColor Green
    cargo build --target $target --release
    
    if ($LASTEXITCODE -ne 0) {
        Write-Host "✗ Failed to build for $target" -ForegroundColor Red
        exit 1
    }
    Write-Host "✓ Successfully built for $target" -ForegroundColor Green
}

# Verify .so files were generated
Write-Host "Verifying generated libraries..." -ForegroundColor Yellow
foreach ($target in $targets) {
    $soFile = "target\$target\release\librust_agent.so"
    if (Test-Path $soFile) {
        $size = (Get-Item $soFile).Length / 1MB
        Write-Host "✓ $soFile ($([math]::Round($size, 2)) MB)" -ForegroundColor Green
    } else {
        Write-Host "✗ Missing: $soFile" -ForegroundColor Red
        exit 1
    }
}

Write-Host ""
Write-Host "=== Build completed successfully ===" -ForegroundColor Green
Write-Host ""
Write-Host "Generated libraries:"
foreach ($target in $targets) {
    Write-Host "  - target\$target\release\librust_agent.so"
}
