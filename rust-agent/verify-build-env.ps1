# Build Environment Verification Script
# Checks if all required tools and configurations are in place

$ErrorActionPreference = "Continue"

Write-Host "=== Build Environment Verification ===" -ForegroundColor Cyan
Write-Host ""

$allChecks = $true

# Check Rust installation
Write-Host "Checking Rust installation..." -ForegroundColor Yellow
$rustVersion = rustc --version 2>$null
if ($LASTEXITCODE -eq 0) {
    Write-Host "✓ Rust: $rustVersion" -ForegroundColor Green
} else {
    Write-Host "✗ Rust is not installed" -ForegroundColor Red
    $allChecks = $false
}

# Check Cargo
$cargoVersion = cargo --version 2>$null
if ($LASTEXITCODE -eq 0) {
    Write-Host "✓ Cargo: $cargoVersion" -ForegroundColor Green
} else {
    Write-Host "✗ Cargo is not installed" -ForegroundColor Red
    $allChecks = $false
}

# Check Android NDK
Write-Host ""
Write-Host "Checking Android NDK..." -ForegroundColor Yellow
if ($env:ANDROID_NDK_HOME) {
    Write-Host "✓ ANDROID_NDK_HOME: $env:ANDROID_NDK_HOME" -ForegroundColor Green
    
    if (Test-Path $env:ANDROID_NDK_HOME) {
        Write-Host "✓ NDK directory exists" -ForegroundColor Green
        
        # Check for toolchain
        $toolchain = Join-Path $env:ANDROID_NDK_HOME "toolchains\llvm\prebuilt\windows-x86_64\bin"
        if (Test-Path $toolchain) {
            Write-Host "✓ NDK toolchain found" -ForegroundColor Green
        } else {
            Write-Host "✗ NDK toolchain not found at $toolchain" -ForegroundColor Red
            $allChecks = $false
        }
    } else {
        Write-Host "✗ NDK directory does not exist" -ForegroundColor Red
        $allChecks = $false
    }
} else {
    Write-Host "✗ ANDROID_NDK_HOME is not set" -ForegroundColor Red
    Write-Host "  Set it with: `$env:ANDROID_NDK_HOME = 'C:\path\to\ndk'" -ForegroundColor Yellow
    $allChecks = $false
}

# Check Rust targets
Write-Host ""
Write-Host "Checking Rust Android targets..." -ForegroundColor Yellow
$targets = @(
    "aarch64-linux-android",
    "armv7-linux-androideabi"
)

$installedTargets = rustup target list --installed 2>$null
foreach ($target in $targets) {
    if ($installedTargets -match $target) {
        Write-Host "✓ Target installed: $target" -ForegroundColor Green
    } else {
        Write-Host "✗ Target not installed: $target" -ForegroundColor Yellow
        Write-Host "  Install with: rustup target add $target" -ForegroundColor Yellow
    }
}

# Check Gradle
Write-Host ""
Write-Host "Checking Gradle..." -ForegroundColor Yellow
$gradleVersion = gradle --version 2>$null
if ($LASTEXITCODE -eq 0) {
    $versionLine = ($gradleVersion | Select-String "Gradle").Line
    Write-Host "✓ $versionLine" -ForegroundColor Green
} else {
    Write-Host "✗ Gradle is not installed or not in PATH" -ForegroundColor Red
    $allChecks = $false
}

# Summary
Write-Host ""
Write-Host "================================" -ForegroundColor Cyan
if ($allChecks) {
    Write-Host "✓ All checks passed! Ready to build." -ForegroundColor Green
} else {
    Write-Host "✗ Some checks failed. Please fix the issues above." -ForegroundColor Red
    exit 1
}
