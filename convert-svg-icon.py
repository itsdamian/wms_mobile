#!/usr/bin/env python3
"""
SVG to PNG Icon Converter for Android
Uses svglib to convert SVG to PNG
"""

import os
import sys

try:
    from PIL import Image
    from svglib.svglib import svg2rlg
    from reportlab.graphics import renderPDF
    from io import BytesIO
except ImportError as e:
    print(f"ERROR: Required package not installed: {e}")
    print("")
    print("Attempting to install required packages...")
    print("")
    os.system("pip install pillow svglib reportlab")
    print("")
    print("Please run this script again after installation.")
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

def convert_svg_to_png_simple(svg_path, output_path, size):
    """
    Convert SVG to PNG using svglib
    This is a workaround for Windows where cairo is not easily available
    """
    try:
        # Load SVG
        drawing = svg2rlg(svg_path)
        
        if drawing is None:
            return False
        
        # Get original dimensions
        orig_width = drawing.width
        orig_height = drawing.height
        
        # Calculate scale
        scale = size / max(orig_width, orig_height)
        
        # Scale the drawing
        drawing.width = orig_width * scale
        drawing.height = orig_height * scale
        drawing.scale(scale, scale)
        
        # Create a temporary PDF (workaround)
        temp_pdf = output_path.replace('.png', '_temp.pdf')
        renderPDF.drawToFile(drawing, temp_pdf)
        
        # Convert PDF to PNG using PIL
        # This is a workaround - ideally we'd use renderPM but it needs cairo
        print(f"[INFO] Created intermediate PDF, converting to PNG...")
        
        # For now, just inform user to use online tool
        os.remove(temp_pdf)
        return False
        
    except Exception as e:
        print(f"Error: {e}")
        return False

def main():
    svg_path = "app/src/main/res/logo.svg"
    
    print("Android Icon Converter (SVG)")
    print("=============================")
    print("")
    
    if not os.path.exists(svg_path):
        print(f"ERROR: {svg_path} not found!")
        sys.exit(1)
    
    print(f"Source: {svg_path}")
    print("")
    print("Due to Windows limitations with SVG rendering libraries,")
    print("please use one of these recommended methods:")
    print("")
    print("=" * 60)
    print("METHOD 1: Android Asset Studio (Easiest, Recommended)")
    print("=" * 60)
    print("")
    print("1. Visit: https://icon.kitchen/")
    print("2. Upload your logo.svg")
    print("3. Adjust padding and background color")
    print("4. Download the generated ZIP")
    print("5. Extract and copy to app/src/main/res/")
    print("")
    print("=" * 60)
    print("METHOD 2: Online SVG to PNG Converter")
    print("=" * 60)
    print("")
    print("1. Visit: https://cloudconvert.com/svg-to-png")
    print("2. Upload: app/src/main/res/logo.svg")
    print("3. Set size to 512x512px")
    print("4. Download as logo.png")
    print("5. Run: python simple-icon-converter.py")
    print("")
    print("=" * 60)
    print("METHOD 3: Install ImageMagick")
    print("=" * 60)
    print("")
    print("1. Download: https://imagemagick.org/script/download.php#windows")
    print("2. Install and add to PATH")
    print("3. Restart PowerShell")
    print("4. Run: .\\convert-icon.ps1")
    print("")

if __name__ == "__main__":
    main()
