#!/usr/bin/env python3
"""
Simple Icon Converter - Uses PIL to resize existing PNG
If you have a PNG version of your logo, this script will create all required sizes
"""

import os
import sys

try:
    from PIL import Image
except ImportError:
    print("ERROR: Pillow not installed!")
    print("Install with: pip install pillow")
    sys.exit(1)

# Define icon sizes
ICON_SIZES = {
    "mipmap-mdpi": 48,
    "mipmap-hdpi": 72,
    "mipmap-xhdpi": 96,
    "mipmap-xxhdpi": 144,
    "mipmap-xxxhdpi": 192,
}

FOREGROUND_SIZES = {
    "mipmap-mdpi": 108,
    "mipmap-hdpi": 162,
    "mipmap-xhdpi": 216,
    "mipmap-xxhdpi": 324,
    "mipmap-xxxhdpi": 432,
}

def resize_image(input_path, output_path, size):
    """Resize image to specified size"""
    try:
        img = Image.open(input_path)
        # Convert to RGBA if not already
        if img.mode != 'RGBA':
            img = img.convert('RGBA')
        
        # Resize with high-quality resampling
        img_resized = img.resize((size, size), Image.Resampling.LANCZOS)
        
        # Save as PNG
        img_resized.save(output_path, 'PNG')
        return True
    except Exception as e:
        print(f"[FAIL] Error: {e}")
        return False

def main():
    print("Simple Android Icon Converter")
    print("==============================")
    print("")
    
    # Check for PNG source
    png_source = None
    possible_sources = [
        "app/src/main/res/logo.png",
        "logo.png",
        "icon.png"
    ]
    
    for source in possible_sources:
        if os.path.exists(source):
            png_source = source
            break
    
    if png_source is None:
        print("ERROR: No PNG source file found!")
        print("")
        print("Please convert your SVG to PNG first:")
        print("  1. Visit: https://cloudconvert.com/svg-to-png")
        print("  2. Upload: app/src/main/res/logo.svg")
        print("  3. Convert to PNG at 512x512px or larger")
        print("  4. Save as: logo.png (in project root)")
        print("  5. Run this script again")
        print("")
        print("Or use Android Asset Studio:")
        print("  https://romannurik.github.io/AndroidAssetStudio/icons-launcher.html")
        sys.exit(1)
    
    print(f"Source: {png_source}")
    print("")
    
    # Convert launcher icons
    print("Converting launcher icons...")
    for density, size in ICON_SIZES.items():
        output_dir = f"app/src/main/res/{density}"
        output_path = f"{output_dir}/ic_launcher.png"
        
        os.makedirs(output_dir, exist_ok=True)
        
        print(f"  {density} ({size}x{size}px)...", end=" ")
        if resize_image(png_source, output_path, size):
            print("[OK]")
        else:
            print("[FAIL]")
    
    print("")
    
    # Convert foreground icons
    print("Converting foreground icons...")
    for density, size in FOREGROUND_SIZES.items():
        output_dir = f"app/src/main/res/{density}"
        output_path = f"{output_dir}/ic_launcher_foreground.png"
        
        os.makedirs(output_dir, exist_ok=True)
        
        print(f"  {density} ({size}x{size}px)...", end=" ")
        if resize_image(png_source, output_path, size):
            print("[OK]")
        else:
            print("[FAIL]")
    
    print("")
    print("Icon conversion completed!")
    print("")
    print("Next steps:")
    print("  1. Run: python update-manifest-icon.py")
    print("  2. Rebuild: .\\gradlew assembleRelease")

if __name__ == "__main__":
    main()
