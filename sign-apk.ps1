# APK Signing Script
param(
    [string]$KeystorePath = "wms-pda-release.jks",
    [string]$KeyAlias = "wms-pda-key",
    [string]$InputApk = "app\build\outputs\apk\release\app-release-unsigned.apk",
    [string]$OutputApk = "app-release-signed.apk"
)

Write-Host "=== APK Signing Tool ===" -ForegroundColor Cyan
Write-Host ""

if (-not (Test-Path $InputApk)) {
    Write-Host "Error: APK not found: $InputApk" -ForegroundColor Red
    exit 1
}

Write-Host "Input: $InputApk" -ForegroundColor Gray
Write-Host "Output: $OutputApk" -ForegroundColor Gray
Write-Host ""

if (-not (Test-Path $KeystorePath)) {
    Write-Host "Keystore not found, creating new one..." -ForegroundColor Yellow
    Write-Host "Please enter password and information" -ForegroundColor Yellow
    Write-Host ""
    
    keytool -genkey -v -keystore $KeystorePath -keyalg RSA -keysize 2048 -validity 10000 -alias $KeyAlias
    
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Error: Keystore creation failed" -ForegroundColor Red
        exit 1
    }
    
    Write-Host ""
    Write-Host "Keystore created successfully" -ForegroundColor Green
    Write-Host ""
}

# Find apksigner
$apksigner = $null
if (-not $env:ANDROID_HOME) {
    $env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
}

if ($env:ANDROID_HOME) {
    $buildToolsPath = Join-Path $env:ANDROID_HOME "build-tools"
    if (Test-Path $buildToolsPath) {
        $latestBuildTools = Get-ChildItem $buildToolsPath | Sort-Object Name -Descending | Select-Object -First 1
        $apksignerPath = Join-Path $latestBuildTools.FullName "apksigner.bat"
        if (Test-Path $apksignerPath) {
            $apksigner = $apksignerPath
        }
    }
}

if ($apksigner) {
    Write-Host "Signing with apksigner (v2/v3 scheme)..." -ForegroundColor Cyan
    & $apksigner sign --ks $KeystorePath --ks-key-alias $KeyAlias --out $OutputApk $InputApk
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host ""
        Write-Host "Verifying signature..." -ForegroundColor Cyan
        & $apksigner verify -v $OutputApk
    }
} else {
    Write-Host "✗ apksigner not found!" -ForegroundColor Red
    Write-Host "  apksigner is required for Target SDK 34+" -ForegroundColor Yellow
    Write-Host "  Please install Android SDK Build Tools" -ForegroundColor Yellow
    exit 1
}

if ($LASTEXITCODE -eq 0) {
    Write-Host ""
    Write-Host "APK signed successfully!" -ForegroundColor Green
    Write-Host ""
    Write-Host "Output: $OutputApk" -ForegroundColor Green
    $size = (Get-Item $OutputApk).Length / 1MB
    Write-Host "Size: $([math]::Round($size, 2)) MB" -ForegroundColor Gray
    Write-Host ""
    Write-Host "Install command:" -ForegroundColor Cyan
    Write-Host "  adb install -r $OutputApk" -ForegroundColor Gray
} else {
    Write-Host ""
    Write-Host "Signing failed" -ForegroundColor Red
    exit 1
}
