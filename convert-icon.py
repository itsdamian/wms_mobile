#!/usr/bin/env python3
"""
SVG to PNG Icon Converter for Android
Converts logo.svg to various Android icon sizes
"""

import os
import sys

try:
    from PIL import Image
    from svglib.svglib import svg2rlg
    from reportlab.graphics import renderPM
except ImportError:
    print("ERROR: Required packages not installed!")
    print("")
    print("Please install the required packages:")
    print("  pip install pillow svglib reportlab")
    print("")
    sys.exit(1)

# Define icon sizes
ICON_SIZES = {
    "mipmap-mdpi": 48,
    "mipmap-hdpi": 72,
    "mipmap-xhdpi": 96,
    "mipmap-xxhdpi": 144,
    "mipmap-xxxhdpi": 192,
}

# Foreground sizes for adaptive icons
FOREGROUND_SIZES = {
    "mipmap-mdpi": 108,
    "mipmap-hdpi": 162,
    "mipmap-xhdpi": 216,
    "mipmap-xxhdpi": 324,
    "mipmap-xxxhdpi": 432,
}

def convert_svg_to_png(svg_path, output_path, size):
    """Convert SVG to PNG at specified size"""
    try:
        # Convert SVG to ReportLab drawing
        drawing = svg2rlg(svg_path)
        
        if drawing is None:
            raise Exception("Failed to load SVG")
        
        # Calculate scale to fit the target size
        scale_x = size / drawing.width
        scale_y = size / drawing.height
        scale = min(scale_x, scale_y)
        
        # Apply scaling
        drawing.width = size
        drawing.height = size
        drawing.scale(scale, scale)
        
        # Render to PNG
        renderPM.drawToFile(drawing, output_path, fmt='PNG')
        
        return True
    except Exception as e:
        print(f"[FAIL] Error: {e}")
        return False

def main():
    svg_path = "app/src/main/res/logo.svg"
    
    print("Android Icon Converter")
    print("======================")
    print("")
    
    if not os.path.exists(svg_path):
        print(f"ERROR: {svg_path} not found!")
        sys.exit(1)
    
    print(f"Source: {svg_path}")
    print("")
    
    # Convert regular icons
    print("Converting launcher icons...")
    for density, size in ICON_SIZES.items():
        output_dir = f"app/src/main/res/{density}"
        output_path = f"{output_dir}/ic_launcher.png"
        
        os.makedirs(output_dir, exist_ok=True)
        
        print(f"  {density} ({size}x{size}px)...", end=" ")
        if convert_svg_to_png(svg_path, output_path, size):
            print("[OK]")
        else:
            print("[FAIL]")
    
    print("")
    
    # Convert foreground icons for adaptive icons
    print("Converting foreground icons (for adaptive icons)...")
    for density, size in FOREGROUND_SIZES.items():
        output_dir = f"app/src/main/res/{density}"
        output_path = f"{output_dir}/ic_launcher_foreground.png"
        
        os.makedirs(output_dir, exist_ok=True)
        
        print(f"  {density} ({size}x{size}px)...", end=" ")
        if convert_svg_to_png(svg_path, output_path, size):
            print("[OK]")
        else:
            print("[FAIL]")
    
    print("")
    print("Icon conversion completed!")
    print("")
    print("Next steps:")
    print("  1. Verify the generated PNG files")
    print("  2. Update AndroidManifest.xml to use the new icons")
    print("  3. Rebuild the app: .\\gradlew assembleRelease")

if __name__ == "__main__":
    main()
