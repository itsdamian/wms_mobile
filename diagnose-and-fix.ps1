# Diagnose and Fix APK Installation Issue
# This script will identify and fix the problem

Write-Host "=== PDA APK Installation Diagnostic ===" -ForegroundColor Cyan
Write-Host ""

# Step 1: Check APK content
Write-Host "[1/5] Checking APK content..." -ForegroundColor Yellow

$apkPath = "app/build/outputs/apk/release/app-release-unsigned.apk"

if (-not (Test-Path $apkPath)) {
    Write-Host "  [FAIL] APK not found: $apkPath" -ForegroundColor Red
    Write-Host "  Run: .\gradlew assembleRelease" -ForegroundColor Yellow
    exit 1
}

Write-Host "  [OK] APK exists: $apkPath" -ForegroundColor Green

# Extract and check
if (Test-Path "check-apk") {
    Remove-Item "check-apk" -Recurse -Force
}
if (Test-Path "check-apk.zip") {
    Remove-Item "check-apk.zip" -Force
}

Copy-Item $apkPath "check-apk.zip" -Force
Expand-Archive "check-apk.zip" -DestinationPath "check-apk" -Force

# Check for lib directory
$hasLibDir = Test-Path "check-apk/lib"

if ($hasLibDir) {
    Write-Host "  [OK] Native libraries found in APK" -ForegroundColor Green
    Get-ChildItem "check-apk/lib" -Recurse -Filter "*.so" | ForEach-Object {
        Write-Host "    - $($_.FullName.Replace((Get-Location).Path + '\check-apk\', ''))" -ForegroundColor Gray
    }
} else {
    Write-Host "  [FAIL] No native libraries found in APK!" -ForegroundColor Red
    Write-Host "  This is why the APK cannot be installed." -ForegroundColor Red
}

Write-Host ""

# Step 2: Check Rust build
Write-Host "[2/5] Checking Rust libraries..." -ForegroundColor Yellow

$rustLibs = @(
    "rust-agent/target/aarch64-linux-android/release/librust_agent.so",
    "rust-agent/target/armv7-linux-androideabi/release/librust_agent.so"
)

$rustBuilt = $false
foreach ($lib in $rustLibs) {
    if (Test-Path $lib) {
        Write-Host "  [OK] Found: $lib" -ForegroundColor Green
        $rustBuilt = $true
    } else {
        Write-Host "  [MISSING] $lib" -ForegroundColor Yellow
    }
}

if (-not $rustBuilt) {
    Write-Host "  [FAIL] Rust libraries not built" -ForegroundColor Red
}

Write-Host ""

# Step 3: Check NDK
Write-Host "[3/5] Checking Android NDK..." -ForegroundColor Yellow

$ndkHome = $env:ANDROID_NDK_HOME
if ($ndkHome -and (Test-Path $ndkHome)) {
    Write-Host "  [OK] NDK found: $ndkHome" -ForegroundColor Green
} else {
    Write-Host "  [FAIL] ANDROID_NDK_HOME not set or invalid" -ForegroundColor Red
    
    # Try to find NDK
    $sdkPath = "$env:LOCALAPPDATA\Android\Sdk"
    if (Test-Path "$sdkPath\ndk") {
        $ndkVersions = Get-ChildItem "$sdkPath\ndk" -Directory
        if ($ndkVersions.Count -gt 0) {
            $latestNdk = $ndkVersions | Sort-Object Name -Descending | Select-Object -First 1
            Write-Host "  [INFO] Found NDK: $($latestNdk.FullName)" -ForegroundColor Cyan
            Write-Host "  [FIX] Set environment variable:" -ForegroundColor Yellow
            Write-Host "    `$env:ANDROID_NDK_HOME = `"$($latestNdk.FullName)`"" -ForegroundColor Cyan
        } else {
            Write-Host "  [INFO] NDK directory exists but is empty" -ForegroundColor Yellow
        }
    } else {
        Write-Host "  [INFO] NDK not installed" -ForegroundColor Yellow
        Write-Host "  [FIX] Install NDK via Android Studio:" -ForegroundColor Yellow
        Write-Host "    Tools -> SDK Manager -> SDK Tools -> NDK (Side by side)" -ForegroundColor Cyan
    }
}

Write-Host ""

# Step 4: Check jniLibs
Write-Host "[4/5] Checking jniLibs directory..." -ForegroundColor Yellow

if (Test-Path "app/src/main/jniLibs") {
    Write-Host "  [OK] jniLibs directory exists" -ForegroundColor Green
    $soFiles = Get-ChildItem "app/src/main/jniLibs" -Recurse -Filter "*.so"
    if ($soFiles.Count -gt 0) {
        Write-Host "  [OK] Found $($soFiles.Count) .so files" -ForegroundColor Green
        foreach ($so in $soFiles) {
            Write-Host "    - $($so.FullName.Replace((Get-Location).Path + '\', ''))" -ForegroundColor Gray
        }
    } else {
        Write-Host "  [FAIL] jniLibs directory is empty" -ForegroundColor Red
    }
} else {
    Write-Host "  [FAIL] jniLibs directory does not exist" -ForegroundColor Red
}

Write-Host ""

# Step 5: Check Rust toolchain
Write-Host "[5/5] Checking Rust toolchain..." -ForegroundColor Yellow

try {
    $cargoVersion = cargo --version 2>$null
    Write-Host "  [OK] Cargo: $cargoVersion" -ForegroundColor Green
    
    # Check Android targets
    $targets = rustup target list --installed 2>$null
    $hasAarch64 = $targets -match "aarch64-linux-android"
    $hasArmv7 = $targets -match "armv7-linux-androideabi"
    
    if ($hasAarch64) {
        Write-Host "  [OK] aarch64-linux-android target installed" -ForegroundColor Green
    } else {
        Write-Host "  [MISSING] aarch64-linux-android target" -ForegroundColor Yellow
        Write-Host "    Install: rustup target add aarch64-linux-android" -ForegroundColor Cyan
    }
    
    if ($hasArmv7) {
        Write-Host "  [OK] armv7-linux-androideabi target installed" -ForegroundColor Green
    } else {
        Write-Host "  [MISSING] armv7-linux-androideabi target" -ForegroundColor Yellow
        Write-Host "    Install: rustup target add armv7-linux-androideabi" -ForegroundColor Cyan
    }
} catch {
    Write-Host "  [FAIL] Rust/Cargo not found" -ForegroundColor Red
    Write-Host "    Install from: https://rustup.rs/" -ForegroundColor Cyan
}

Write-Host ""
Write-Host "=== Diagnosis Summary ===" -ForegroundColor Cyan
Write-Host ""

# Determine the issue
if (-not $hasLibDir) {
    Write-Host "鉀?ROOT CAUSE: APK is missing native libraries (.so files)" -ForegroundColor Red
    Write-Host ""
    Write-Host "This happens because:" -ForegroundColor Yellow
    Write-Host "  1. Rust libraries were not built before Android build" -ForegroundColor Yellow
    Write-Host "  2. The .so files were not copied to jniLibs directory" -ForegroundColor Yellow
    Write-Host "  3. Android build process couldn't find the libraries to package" -ForegroundColor Yellow
    Write-Host ""
    Write-Host "=== SOLUTION ===" -ForegroundColor Green
    Write-Host ""
    
    if (-not $ndkHome -or -not (Test-Path $ndkHome)) {
        Write-Host "Step 1: Install Android NDK" -ForegroundColor Cyan
        Write-Host "  - Open Android Studio" -ForegroundColor White
        Write-Host "  - Go to: Tools -> SDK Manager -> SDK Tools" -ForegroundColor White
        Write-Host "  - Check: NDK (Side by side)" -ForegroundColor White
        Write-Host "  - Click Apply and wait for installation" -ForegroundColor White
        Write-Host ""
        Write-Host "Step 2: Set NDK environment variable" -ForegroundColor Cyan
        Write-Host "  After NDK installation, find the path (usually like):" -ForegroundColor White
        Write-Host "  C:\Users\YourName\AppData\Local\Android\Sdk\ndk\26.x.xxxxx" -ForegroundColor White
        Write-Host ""
        Write-Host "  Then run in PowerShell:" -ForegroundColor White
        Write-Host '  $env:ANDROID_NDK_HOME = "C:\Users\damia\AppData\Local\Android\Sdk\ndk\26.x.xxxxx"' -ForegroundColor Cyan
        Write-Host ""
        Write-Host "Step 3: Install Rust Android targets" -ForegroundColor Cyan
        Write-Host "  rustup target add aarch64-linux-android" -ForegroundColor Cyan
        Write-Host "  rustup target add armv7-linux-androideabi" -ForegroundColor Cyan
        Write-Host ""
        Write-Host "Step 4: Build everything" -ForegroundColor Cyan
        Write-Host "  .\build-release.ps1" -ForegroundColor Cyan
        Write-Host ""
    } else {
        Write-Host "Step 1: Install Rust Android targets (if not already)" -ForegroundColor Cyan
        Write-Host "  rustup target add aarch64-linux-android" -ForegroundColor Cyan
        Write-Host "  rustup target add armv7-linux-androideabi" -ForegroundColor Cyan
        Write-Host ""
        Write-Host "Step 2: Build Rust libraries" -ForegroundColor Cyan
        Write-Host "  cd rust-agent" -ForegroundColor Cyan
        Write-Host "  cargo build --target aarch64-linux-android --release" -ForegroundColor Cyan
        Write-Host "  cargo build --target armv7-linux-androideabi --release" -ForegroundColor Cyan
        Write-Host "  cd .." -ForegroundColor Cyan
        Write-Host ""
        Write-Host "Step 3: Copy libraries and rebuild" -ForegroundColor Cyan
        Write-Host "  .\gradlew copyRustLibs" -ForegroundColor Cyan
        Write-Host "  .\gradlew assembleRelease" -ForegroundColor Cyan
        Write-Host ""
    }
} else {
    Write-Host "鉁?APK contains native libraries" -ForegroundColor Green
    Write-Host ""
    Write-Host "The installation issue might be:" -ForegroundColor Yellow
    Write-Host "  1. APK is not signed (most likely)" -ForegroundColor Yellow
    Write-Host "  2. PDA security settings block unsigned apps" -ForegroundColor Yellow
    Write-Host "  3. Architecture mismatch (less likely)" -ForegroundColor Yellow
    Write-Host ""
    Write-Host "=== SOLUTION ===" -ForegroundColor Green
    Write-Host ""
    Write-Host "Try signing the APK or enable 'Install from Unknown Sources' on your PDA" -ForegroundColor Cyan
}

# Cleanup
Write-Host ""
Write-Host "Cleaning up..." -ForegroundColor Gray
Remove-Item "check-apk" -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item "check-apk.zip" -Force -ErrorAction SilentlyContinue

Write-Host ""
Write-Host "Diagnostic complete." -ForegroundColor Cyan
