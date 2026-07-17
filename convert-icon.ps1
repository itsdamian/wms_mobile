# SVG to PNG Icon Converter for Android
# This script converts logo.svg to various Android icon sizes

$svgPath = "app/src/main/res/logo.svg"

# Define icon sizes for different densities
$iconSizes = @{
    "mipmap-mdpi" = 48
    "mipmap-hdpi" = 72
    "mipmap-xhdpi" = 96
    "mipmap-xxhdpi" = 144
    "mipmap-xxxhdpi" = 192
}

# Foreground icon sizes (for adaptive icons, should be larger)
$foregroundSizes = @{
    "mipmap-mdpi" = 108
    "mipmap-hdpi" = 162
    "mipmap-xhdpi" = 216
    "mipmap-xxhdpi" = 324
    "mipmap-xxxhdpi" = 432
}

Write-Host "Android Icon Converter" -ForegroundColor Cyan
Write-Host "======================" -ForegroundColor Cyan
Write-Host ""

# Check if ImageMagick is installed
$magickInstalled = $false
try {
    $null = magick --version 2>$null
    $magickInstalled = $true
    Write-Host "[OK] ImageMagick detected" -ForegroundColor Green
} catch {
    Write-Host "[!] ImageMagick not found" -ForegroundColor Yellow
}

# Check if Inkscape is installed
$inkscapeInstalled = $false
try {
    $null = inkscape --version 2>$null
    $inkscapeInstalled = $true
    Write-Host "[OK] Inkscape detected" -ForegroundColor Green
} catch {
    Write-Host "[!] Inkscape not found" -ForegroundColor Yellow
}

Write-Host ""

if (-not $magickInstalled -and -not $inkscapeInstalled) {
    Write-Host "ERROR: Neither ImageMagick nor Inkscape is installed!" -ForegroundColor Red
    Write-Host ""
    Write-Host "Please install one of the following:" -ForegroundColor Yellow
    Write-Host "  1. ImageMagick: https://imagemagick.org/script/download.php#windows" -ForegroundColor Yellow
    Write-Host "     - Download and install the Windows installer" -ForegroundColor Yellow
    Write-Host "     - Make sure to check 'Add to PATH' during installation" -ForegroundColor Yellow
    Write-Host ""
    Write-Host "  2. Inkscape: https://inkscape.org/release/" -ForegroundColor Yellow
    Write-Host "     - Download and install the Windows installer" -ForegroundColor Yellow
    Write-Host ""
    Write-Host "After installation, restart PowerShell and run this script again." -ForegroundColor Yellow
    Write-Host ""
    Write-Host "Alternative: Use an online converter" -ForegroundColor Cyan
    Write-Host "  - Visit: https://cloudconvert.com/svg-to-png" -ForegroundColor Cyan
    Write-Host "  - Upload: $svgPath" -ForegroundColor Cyan
    Write-Host "  - Convert to PNG at the following sizes and save to:" -ForegroundColor Cyan
    foreach ($density in $iconSizes.Keys | Sort-Object) {
        $size = $iconSizes[$density]
        Write-Host "    - ${size}x${size}px -> app/src/main/res/$density/ic_launcher.png" -ForegroundColor Cyan
    }
    exit 1
}

# Convert using available tool
if ($inkscapeInstalled) {
    Write-Host "Using Inkscape for conversion..." -ForegroundColor Green
    Write-Host ""
    
    foreach ($density in $iconSizes.Keys) {
        $size = $iconSizes[$density]
        $outputPath = "app/src/main/res/$density/ic_launcher.png"
        
        Write-Host "Converting to $density (${size}x${size}px)..." -ForegroundColor Cyan
        inkscape $svgPath --export-type=png --export-filename=$outputPath --export-width=$size --export-height=$size
        
        if ($LASTEXITCODE -eq 0) {
            Write-Host "  [OK] Created $outputPath" -ForegroundColor Green
        } else {
            Write-Host "  [FAIL] Failed to create $outputPath" -ForegroundColor Red
        }
    }
    
    Write-Host ""
    Write-Host "Creating foreground icons for adaptive icons..." -ForegroundColor Cyan
    foreach ($density in $foregroundSizes.Keys) {
        $size = $foregroundSizes[$density]
        $outputPath = "app/src/main/res/$density/ic_launcher_foreground.png"
        
        Write-Host "Converting to $density foreground (${size}x${size}px)..." -ForegroundColor Cyan
        inkscape $svgPath --export-type=png --export-filename=$outputPath --export-width=$size --export-height=$size
        
        if ($LASTEXITCODE -eq 0) {
            Write-Host "  [OK] Created $outputPath" -ForegroundColor Green
        } else {
            Write-Host "  [FAIL] Failed to create $outputPath" -ForegroundColor Red
        }
    }
    
} elseif ($magickInstalled) {
    Write-Host "Using ImageMagick for conversion..." -ForegroundColor Green
    Write-Host ""
    
    foreach ($density in $iconSizes.Keys) {
        $size = $iconSizes[$density]
        $outputPath = "app/src/main/res/$density/ic_launcher.png"
        
        Write-Host "Converting to $density (${size}x${size}px)..." -ForegroundColor Cyan
        magick convert -background none -resize "${size}x${size}" $svgPath $outputPath
        
        if ($LASTEXITCODE -eq 0) {
            Write-Host "  [OK] Created $outputPath" -ForegroundColor Green
        } else {
            Write-Host "  [FAIL] Failed to create $outputPath" -ForegroundColor Red
        }
    }
    
    Write-Host ""
    Write-Host "Creating foreground icons for adaptive icons..." -ForegroundColor Cyan
    foreach ($density in $foregroundSizes.Keys) {
        $size = $foregroundSizes[$density]
        $outputPath = "app/src/main/res/$density/ic_launcher_foreground.png"
        
        Write-Host "Converting to $density foreground (${size}x${size}px)..." -ForegroundColor Cyan
        magick convert -background none -resize "${size}x${size}" $svgPath $outputPath
        
        if ($LASTEXITCODE -eq 0) {
            Write-Host "  [OK] Created $outputPath" -ForegroundColor Green
        } else {
            Write-Host "  [FAIL] Failed to create $outputPath" -ForegroundColor Red
        }
    }
}

Write-Host ""
Write-Host "Icon conversion completed!" -ForegroundColor Green
Write-Host ""
Write-Host "Next steps:" -ForegroundColor Yellow
Write-Host "  1. Verify the generated PNG files look correct" -ForegroundColor Yellow
Write-Host "  2. Update AndroidManifest.xml to use the new icons" -ForegroundColor Yellow
Write-Host "  3. Rebuild the app: .\gradlew assembleRelease" -ForegroundColor Yellow
