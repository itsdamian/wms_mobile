# Setup NDK Environment and Build
# This script properly configures NDK paths and builds the project

Write-Host "=== NDK Setup and Build ===" -ForegroundColor Cyan
Write-Host ""

# Find NDK
Write-Host "[1/5] Locating Android NDK..." -ForegroundColor Yellow

$sdkPath = "$env:LOCALAPPDATA\Android\Sdk"
$ndkBasePath = "$sdkPath\ndk"

if (-not (Test-Path $ndkBasePath)) {
    Write-Host "  [FAIL] NDK not found at: $ndkBasePath" -ForegroundColor Red
    Write-Host ""
    Write-Host "Please install NDK via Android Studio:" -ForegroundColor Yellow
    Write-Host "  Tools -> SDK Manager -> SDK Tools -> NDK (Side by side)" -ForegroundColor White
    exit 1
}

$ndkDirs = Get-ChildItem $ndkBasePath -Directory | Sort-Object Name -Descending

if ($ndkDirs.Count -eq 0) {
    Write-Host "  [FAIL] No NDK versions found" -ForegroundColor Red
    exit 1
}

$ndkPath = $ndkDirs[0].FullName
$ndkVersion = $ndkDirs[0].Name

Write-Host "  [OK] Found NDK: $ndkVersion" -ForegroundColor Green
Write-Host "  [OK] Path: $ndkPath" -ForegroundColor Green

# Set environment variables
$env:ANDROID_NDK_HOME = $ndkPath
$env:NDK_HOME = $ndkPath

# Determine host platform
$hostTag = if ($env:PROCESSOR_ARCHITECTURE -eq "AMD64") { "windows-x86_64" } else { "windows" }
$toolchainPath = "$ndkPath\toolchains\llvm\prebuilt\$hostTag\bin"

if (-not (Test-Path $toolchainPath)) {
    Write-Host "  [FAIL] Toolchain not found at: $toolchainPath" -ForegroundColor Red
    exit 1
}

Write-Host "  [OK] Toolchain: $toolchainPath" -ForegroundColor Green

# Add toolchain to PATH
$env:PATH = "$toolchainPath;$env:PATH"

Write-Host ""

# Set API level (Android 8.0 = API 26)
$apiLevel = 26
$env:ANDROID_API_LEVEL = $apiLevel

Write-Host "[2/5] Configuring build environment..." -ForegroundColor Yellow
Write-Host "  API Level: $apiLevel" -ForegroundColor Gray
Write-Host "  Host: $hostTag" -ForegroundColor Gray

# Set CC and AR for each target
$env:CC_aarch64_linux_android = "$toolchainPath\aarch64-linux-android$apiLevel-clang.cmd"
$env:AR_aarch64_linux_android = "$toolchainPath\llvm-ar.exe"
$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = "$toolchainPath\aarch64-linux-android$apiLevel-clang.cmd"

$env:CC_armv7_linux_androideabi = "$toolchainPath\armv7a-linux-androideabi$apiLevel-clang.cmd"
$env:AR_armv7_linux_androideabi = "$toolchainPath\llvm-ar.exe"
$env:CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER = "$toolchainPath\armv7a-linux-androideabi$apiLevel-clang.cmd"

Write-Host "  [OK] Environment configured" -ForegroundColor Green

Write-Host ""

# Build Rust libraries
Write-Host "[3/5] Building Rust libraries..." -ForegroundColor Yellow

Push-Location rust-agent

Write-Host "  Building for aarch64-linux-android..." -ForegroundColor Cyan
cargo build --target aarch64-linux-android --release

if ($LASTEXITCODE -ne 0) {
    Write-Host "  [FAIL] ARM64 build failed" -ForegroundColor Red
    Pop-Location
    exit 1
}
Write-Host "  [OK] ARM64 build completed" -ForegroundColor Green

Write-Host "  Building for armv7-linux-androideabi..." -ForegroundColor Cyan
cargo build --target armv7-linux-androideabi --release

if ($LASTEXITCODE -ne 0) {
    Write-Host "  [FAIL] ARMv7 build failed" -ForegroundColor Red
    Pop-Location
    exit 1
}
Write-Host "  [OK] ARMv7 build completed" -ForegroundColor Green

Pop-Location

Write-Host ""

# Copy libraries
Write-Host "[4/5] Copying libraries and building APK..." -ForegroundColor Yellow

Write-Host "  Copying Rust libraries..." -ForegroundColor Cyan
.\gradlew copyRustLibs

if ($LASTEXITCODE -ne 0) {
    Write-Host "  [FAIL] Failed to copy libraries" -ForegroundColor Red
    exit 1
}
Write-Host "  [OK] Libraries copied" -ForegroundColor Green

Write-Host "  Building release APK..." -ForegroundColor Cyan
.\gradlew clean | Out-Null
.\gradlew assembleRelease

if ($LASTEXITCODE -ne 0) {
    Write-Host "  [FAIL] APK build failed" -ForegroundColor Red
    exit 1
}
Write-Host "  [OK] APK built successfully" -ForegroundColor Green

Write-Host ""

# Verify
Write-Host "[5/5] Verifying APK..." -ForegroundColor Yellow

$apkPath = "app/build/outputs/apk/release/app-release-unsigned.apk"

if (Test-Path $apkPath) {
    $apkSize = (Get-Item $apkPath).Length / 1MB
    Write-Host "  [OK] APK: $([math]::Round($apkSize, 2)) MB" -ForegroundColor Green
    
    # Verify native libraries
    Copy-Item $apkPath "verify.zip" -Force
    Expand-Archive "verify.zip" -DestinationPath "verify" -Force
    
    if (Test-Path "verify/lib") {
        $soCount = (Get-ChildItem "verify/lib" -Recurse -Filter "*.so").Count
        Write-Host "  [OK] Contains $soCount native libraries" -ForegroundColor Green
    } else {
        Write-Host "  [FAIL] No native libraries!" -ForegroundColor Red
    }
    
    Remove-Item "verify" -Recurse -Force
    Remove-Item "verify.zip" -Force
}

Write-Host ""
Write-Host "=== Build Complete ===" -ForegroundColor Green
Write-Host ""
Write-Host "APK Location:" -ForegroundColor Cyan
Write-Host "  $apkPath" -ForegroundColor White
Write-Host ""
Write-Host "Ready to install on PDA!" -ForegroundColor Green
