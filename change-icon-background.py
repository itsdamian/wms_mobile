#!/usr/bin/env python3
"""
Change Android Icon Background Color
"""

import sys
import re

def update_background_color(color):
    """Update icon background color in XML"""
    file_path = "app/src/main/res/values/ic_launcher_background.xml"
    
    # Validate color format
    if not re.match(r'^#[0-9A-Fa-f]{6}$', color):
        print(f"ERROR: Invalid color format: {color}")
        print("Please use format: #RRGGBB (e.g., #3DDC84)")
        return False
    
    try:
        with open(file_path, 'r', encoding='utf-8') as f:
            content = f.read()
        
        # Replace color
        new_content = re.sub(
            r'<color name="ic_launcher_background">#[0-9A-Fa-f]{6}</color>',
            f'<color name="ic_launcher_background">{color}</color>',
            content
        )
        
        with open(file_path, 'w', encoding='utf-8') as f:
            f.write(new_content)
        
        print(f"[OK] Background color updated to: {color}")
        return True
        
    except Exception as e:
        print(f"[FAIL] Error: {e}")
        return False

def main():
    print("Android Icon Background Color Changer")
    print("======================================")
    print("")
    
    if len(sys.argv) < 2:
        print("Current background color: #3DDC84")
        print("")
        print("Usage:")
        print("  python change-icon-background.py #RRGGBB")
        print("")
        print("Examples:")
        print("  python change-icon-background.py #FFFFFF  (White)")
        print("  python change-icon-background.py #000000  (Black)")
        print("  python change-icon-background.py #2196F3  (Blue)")
        print("  python change-icon-background.py #4CAF50  (Green)")
        sys.exit(0)
    
    color = sys.argv[1]
    
    if update_background_color(color):
        print("")
        print("Remember to rebuild the app:")
        print("  .\\gradlew assembleRelease")
    else:
        sys.exit(1)

if __name__ == "__main__":
    main()
