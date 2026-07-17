# Complete Build Script with NDK Auto-detection
# This script will find NDK, build Rust, and create a working APK

Write-Host "=== Complete Build with NDK ===" -ForegroundColor Cyan
Write-Host ""

# Step 1: Find and set NDK
Write-Host "[1/4] Finding Android NDK..." -ForegroundColor Yellow

$sdkPath = "$env:LOCALAPPDATA\Android\Sdk"
$ndkBasePath = "$sdkPath\ndk"

if (Test-Path $ndkBasePath) {
    $ndkDirs = Get-ChildItem $ndkBasePath -Directory | Sort-Object Name -Descending
    
    if ($ndkDirs.Count -gt 0) {
        $ndkPath = $ndkDirs[0].FullName
        $env:ANDROID_NDK_HOME = $ndkPath
        Write-Host "  [OK] Found NDK: $ndkPath" -ForegroundColor Green
        Write-Host "  [OK] ANDROID_NDK_HOME set" -ForegroundColor Green
    } else {
        Write-Host "  [FAIL] NDK directory is empty" -ForegroundColor Red
        Write-Host ""
        Write-Host "Please install NDK first:" -ForegroundColor Yellow
        Write-Host "  1. Open Android Studio" -ForegroundColor White
        Write-Host "  2. Tools -> SDK Manager -> SDK Tools" -ForegroundColor White
        Write-Host "  3. Check 'NDK (Side by side)'" -ForegroundColor White
        Write-Host "  4. Click Apply" -ForegroundColor White
        exit 1
    }
} else {
    Write-Host "  [FAIL] NDK not found at: $ndkBasePath" -ForegroundColor Red
    Write-Host ""
    Write-Host "Please install NDK via Android Studio" -ForegroundColor Yellow
    exit 1
}

Write-Host ""

# Step 2: Build Rust libraries
Write-Host "[2/4] Building Rust libraries..." -ForegroundColor Yellow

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

# Step 3: Copy libraries and build APK
Write-Host "[3/4] Copying libraries and building APK..." -ForegroundColor Yellow

Write-Host "  Copying Rust libraries..." -ForegroundColor Cyan
.\gradlew copyRustLibs

if ($LASTEXITCODE -ne 0) {
    Write-Host "  [FAIL] Failed to copy libraries" -ForegroundColor Red
    exit 1
}
Write-Host "  [OK] Libraries copied" -ForegroundColor Green

Write-Host "  Cleaning previous build..." -ForegroundColor Cyan
.\gradlew clean | Out-Null

Write-Host "  Building release APK..." -ForegroundColor Cyan
.\gradlew assembleRelease

if ($LASTEXITCODE -ne 0) {
    Write-Host "  [FAIL] APK build failed" -ForegroundColor Red
    exit 1
}
Write-Host "  [OK] APK built successfully" -ForegroundColor Green

Write-Host ""

# Step 4: Verify
Write-Host "[4/4] Verifying APK..." -ForegroundColor Yellow

$apkPath = "app/build/outputs/apk/release/app-release-unsigned.apk"

if (Test-Path $apkPath) {
    $apkSize = (Get-Item $apkPath).Length / 1MB
    Write-Host "  [OK] APK created: $apkPath" -ForegroundColor Green
    Write-Host "  [OK] Size: $([math]::Round($apkSize, 2)) MB" -ForegroundColor Green
    
    # Quick check for lib directory
    Copy-Item $apkPath "temp-check.zip" -Force
    Expand-Archive "temp-check.zip" -DestinationPath "temp-check" -Force
    
    if (Test-Path "temp-check/lib") {
        $soFiles = Get-ChildItem "temp-check/lib" -Recurse -Filter "*.so"
        Write-Host "  [OK] Native libraries found: $($soFiles.Count) files" -ForegroundColor Green
        
        foreach ($so in $soFiles) {
            $relativePath = $so.FullName.Replace((Get-Location).Path + "\temp-check\", "")
            Write-Host "    - $relativePath" -ForegroundColor Gray
        }
    } else {
        Write-Host "  [FAIL] No native libraries in APK!" -ForegroundColor Red
    }
    
    Remove-Item "temp-check" -Recurse -Force
    Remove-Item "temp-check.zip" -Force
} else {
    Write-Host "  [FAIL] APK not found" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "=== Build Complete ===" -ForegroundColor Green
Write-Host ""
Write-Host "APK ready for installation:" -ForegroundColor Cyan
Write-Host "  $apkPath" -ForegroundColor White
Write-Host ""
Write-Host "Install to PDA:" -ForegroundColor Cyan
Write-Host "  1. Transfer APK to PDA" -ForegroundColor White
Write-Host "  2. Open file manager on PDA" -ForegroundColor White
Write-Host "  3. Tap the APK file to install" -ForegroundColor White
Write-Host ""
Write-Host "Or via ADB:" -ForegroundColor Cyan
Write-Host "  adb install -r $apkPath" -ForegroundColor White
