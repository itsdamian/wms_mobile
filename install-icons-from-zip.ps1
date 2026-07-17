# Install Android Icons from Icon Kitchen ZIP
# Usage: .\install-icons-from-zip.ps1 [path-to-zip]

param(
    [string]$ZipPath = ""
)

Write-Host "Android Icon Installer" -ForegroundColor Cyan
Write-Host "======================" -ForegroundColor Cyan
Write-Host ""

# If no path provided, try to find in Downloads
if ($ZipPath -eq "") {
    $downloadsPath = "$env:USERPROFILE\Downloads"
    $possibleZips = Get-ChildItem -Path $downloadsPath -Filter "*.zip" | 
                    Where-Object { $_.Name -match "icon|launcher" } |
                    Sort-Object LastWriteTime -Descending |
                    Select-Object -First 5
    
    if ($possibleZips.Count -eq 0) {
        Write-Host "ERROR: No ZIP file specified and none found in Downloads" -ForegroundColor Red
        Write-Host ""
        Write-Host "Usage:" -ForegroundColor Yellow
        Write-Host "  .\install-icons-from-zip.ps1 path\to\your\icon-zip.zip" -ForegroundColor Yellow
        Write-Host ""
        Write-Host "Or download from: https://icon.kitchen/" -ForegroundColor Yellow
        exit 1
    }
    
    Write-Host "Found recent ZIP files in Downloads:" -ForegroundColor Yellow
    for ($i = 0; $i -lt $possibleZips.Count; $i++) {
        Write-Host "  [$i] $($possibleZips[$i].Name) - $($possibleZips[$i].LastWriteTime)" -ForegroundColor Cyan
    }
    Write-Host ""
    
    $selection = Read-Host "Select a file (0-$($possibleZips.Count - 1)) or press Enter to cancel"
    
    if ($selection -eq "") {
        Write-Host "Cancelled." -ForegroundColor Yellow
        exit 0
    }
    
    $ZipPath = $possibleZips[[int]$selection].FullName
}

# Verify ZIP exists
if (-not (Test-Path $ZipPath)) {
    Write-Host "ERROR: ZIP file not found: $ZipPath" -ForegroundColor Red
    exit 1
}

Write-Host "Using ZIP: $ZipPath" -ForegroundColor Green
Write-Host ""

# Create temp directory
$tempDir = "temp-icons-extract"
if (Test-Path $tempDir) {
    Remove-Item -Path $tempDir -Recurse -Force
}

Write-Host "Extracting ZIP..." -ForegroundColor Cyan
Expand-Archive -Path $ZipPath -DestinationPath $tempDir -Force

# Find mipmap directories
$mipmapDirs = Get-ChildItem -Path $tempDir -Recurse -Directory -Filter "mipmap-*"

if ($mipmapDirs.Count -eq 0) {
    Write-Host "ERROR: No mipmap directories found in ZIP" -ForegroundColor Red
    Write-Host ""
    Write-Host "This might not be an Android icon ZIP file." -ForegroundColor Yellow
    Write-Host "Please download from: https://icon.kitchen/" -ForegroundColor Yellow
    Remove-Item -Path $tempDir -Recurse -Force
    exit 1
}

Write-Host "Found $($mipmapDirs.Count) mipmap directories" -ForegroundColor Green
Write-Host ""

# Copy mipmap directories
Write-Host "Installing icons..." -ForegroundColor Cyan
$destPath = "app/src/main/res"

foreach ($dir in $mipmapDirs) {
    $dirName = $dir.Name
    $destDir = Join-Path $destPath $dirName
    
    Write-Host "  Copying $dirName..." -ForegroundColor Cyan
    
    # Create destination directory if it doesn't exist
    if (-not (Test-Path $destDir)) {
        New-Item -ItemType Directory -Path $destDir -Force | Out-Null
    }
    
    # Copy PNG files
    $pngFiles = Get-ChildItem -Path $dir.FullName -Filter "*.png"
    foreach ($png in $pngFiles) {
        Copy-Item -Path $png.FullName -Destination $destDir -Force
        Write-Host "    [OK] $($png.Name)" -ForegroundColor Green
    }
}

# Clean up
Write-Host ""
Write-Host "Cleaning up..." -ForegroundColor Cyan
Remove-Item -Path $tempDir -Recurse -Force

Write-Host ""
Write-Host "Icons installed successfully!" -ForegroundColor Green
Write-Host ""

# Verify installation
Write-Host "Verifying installation..." -ForegroundColor Cyan
$installedIcons = Get-ChildItem -Path "app/src/main/res/mipmap-*" -Recurse -Filter "*.png"
Write-Host "  Found $($installedIcons.Count) icon files" -ForegroundColor Green
Write-Host ""

# List installed files
Write-Host "Installed icons:" -ForegroundColor Cyan
foreach ($icon in $installedIcons | Sort-Object DirectoryName, Name) {
    $relativePath = $icon.FullName.Replace((Get-Location).Path + "\", "")
    Write-Host "  ✓ $relativePath" -ForegroundColor Gray
}

Write-Host ""
Write-Host "Next steps:" -ForegroundColor Yellow
Write-Host "  1. Verify icons look correct" -ForegroundColor Yellow
Write-Host "  2. Rebuild app: .\gradlew assembleRelease" -ForegroundColor Yellow
Write-Host "  3. Install on device: adb install app/build/outputs/apk/release/app-release-unsigned.apk" -ForegroundColor Yellow
