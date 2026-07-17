# Complete Release Build Script
# This script builds both Rust agent and Android APK

param(
    [switch]$SkipRust,
    [switch]$SkipTests,
    [string]$BuildType = "release"
)

$ErrorActionPreference = "Stop"

Write-Host "=== WMS PDA Print Agent - Release Build ===" -ForegroundColor Cyan
Write-Host ""

# Function to check command exists
function Test-Command {
    param($Command)
    $null -ne (Get-Command $Command -ErrorAction SilentlyContinue)
}

# Verify prerequisites
Write-Host "Verifying build prerequisites..." -ForegroundColor Yellow

if (-not (Test-Command "cargo")) {
    Write-Host "✗ Cargo not found. Please install Rust from https://rustup.rs/" -ForegroundColor Red
    exit 1
}
Write-Host "✓ Cargo found" -ForegroundColor Green

if (-not (Test-Path ".\gradlew.bat")) {
    Write-Host "✗ Gradle wrapper not found" -ForegroundColor Red
    exit 1
}
Write-Host "✓ Gradle wrapper found" -ForegroundColor Green

# Build Rust agent
if (-not $SkipRust) {
    Write-Host ""
    Write-Host "=== Building Rust Agent ===" -ForegroundColor Cyan
    
    if ($env:ANDROID_NDK_HOME) {
        Write-Host "Building for Android targets..." -ForegroundColor Yellow
        
        Push-Location rust-agent
        try {
            # Check if targets are installed
            $installedTargets = rustup target list --installed
            
            $targets = @("aarch64-linux-android", "armv7-linux-androideabi")
            foreach ($target in $targets) {
                if ($installedTargets -notmatch $target) {
                    Write-Host "Installing target: $target" -ForegroundColor Yellow
                    rustup target add $target
                }
            }
            
            # Build for each target
            foreach ($target in $targets) {
                Write-Host "Building for $target..." -ForegroundColor Green
                cargo build --target $target --release
                
                if ($LASTEXITCODE -ne 0) {
                    Write-Host "✗ Failed to build for $target" -ForegroundColor Red
                    exit 1
                }
            }
            
            Write-Host "✓ Rust agent built successfully" -ForegroundColor Green
        }
        finally {
            Pop-Location
        }
    } else {
        Write-Host "⚠ ANDROID_NDK_HOME not set, skipping Rust build" -ForegroundColor Yellow
        Write-Host "  The Gradle build will fail if .so files are not present" -ForegroundColor Yellow
    }
} else {
    Write-Host "Skipping Rust build (--SkipRust flag)" -ForegroundColor Yellow
}

# Run tests
if (-not $SkipTests) {
    Write-Host ""
    Write-Host "=== Running Tests ===" -ForegroundColor Cyan
    
    # Rust tests
    Write-Host "Running Rust tests..." -ForegroundColor Yellow
    Push-Location rust-agent
    try {
        cargo test --release
        if ($LASTEXITCODE -ne 0) {
            Write-Host "⚠ Some Rust tests failed" -ForegroundColor Yellow
        } else {
            Write-Host "✓ Rust tests passed" -ForegroundColor Green
        }
    }
    finally {
        Pop-Location
    }
    
    # Android unit tests
    Write-Host "Running Android unit tests..." -ForegroundColor Yellow
    .\gradlew.bat test
    if ($LASTEXITCODE -ne 0) {
        Write-Host "⚠ Some Android tests failed" -ForegroundColor Yellow
    } else {
        Write-Host "✓ Android tests passed" -ForegroundColor Green
    }
} else {
    Write-Host "Skipping tests (--SkipTests flag)" -ForegroundColor Yellow
}

# Build Android APK
Write-Host ""
Write-Host "=== Building Android APK ===" -ForegroundColor Cyan

if ($BuildType -eq "release") {
    Write-Host "Building release APK..." -ForegroundColor Yellow
    .\gradlew.bat assembleRelease
} else {
    Write-Host "Building debug APK..." -ForegroundColor Yellow
    .\gradlew.bat assembleDebug
}

if ($LASTEXITCODE -ne 0) {
    Write-Host "✗ APK build failed" -ForegroundColor Red
    exit 1
}

Write-Host "✓ APK built successfully" -ForegroundColor Green

# Show output location
Write-Host ""
Write-Host "=== Build Complete ===" -ForegroundColor Green
Write-Host ""

if ($BuildType -eq "release") {
    $apkPath = "app\build\outputs\apk\release\app-release-unsigned.apk"
    if (Test-Path $apkPath) {
        $size = (Get-Item $apkPath).Length / 1MB
        Write-Host "Release APK: $apkPath" -ForegroundColor Cyan
        Write-Host "Size: $([math]::Round($size, 2)) MB" -ForegroundColor Cyan
        Write-Host ""
        Write-Host "⚠ Note: Release APK needs to be signed before installation" -ForegroundColor Yellow
        Write-Host "Sign with: jarsigner -keystore your-keystore.jks $apkPath your-alias" -ForegroundColor Yellow
    }
} else {
    $apkPath = "app\build\outputs\apk\debug\app-debug.apk"
    if (Test-Path $apkPath) {
        $size = (Get-Item $apkPath).Length / 1MB
        Write-Host "Debug APK: $apkPath" -ForegroundColor Cyan
        Write-Host "Size: $([math]::Round($size, 2)) MB" -ForegroundColor Cyan
        Write-Host ""
        Write-Host "Install with: adb install $apkPath" -ForegroundColor Cyan
    }
}

Write-Host ""
Write-Host "Build artifacts:" -ForegroundColor Yellow
Write-Host "  - Rust libraries: rust-agent\target\<arch>\release\librust_agent.so"
Write-Host "  - Android APK: $apkPath"
