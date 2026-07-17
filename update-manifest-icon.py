#!/usr/bin/env python3
"""
Update AndroidManifest.xml to use custom icons
"""

import re

manifest_path = "app/src/main/AndroidManifest.xml"

print("Updating AndroidManifest.xml...")
print("")

try:
    with open(manifest_path, 'r', encoding='utf-8') as f:
        content = f.read()
    
    # Check if icon attributes already exist
    if 'android:icon=' in content:
        print("[INFO] Icon attribute already exists, updating...")
        # Update existing icon
        content = re.sub(
            r'android:icon="[^"]*"',
            'android:icon="@mipmap/ic_launcher"',
            content
        )
    else:
        print("[INFO] Adding icon attribute...")
        # Add icon attribute to <application> tag
        content = re.sub(
            r'(<application[^>]*)(android:allowBackup)',
            r'\1android:icon="@mipmap/ic_launcher"\n        \2',
            content
        )
    
    # Check if roundIcon exists
    if 'android:roundIcon=' in content:
        print("[INFO] Round icon attribute already exists, updating...")
        content = re.sub(
            r'android:roundIcon="[^"]*"',
            'android:roundIcon="@mipmap/ic_launcher_round"',
            content
        )
    else:
        print("[INFO] Adding round icon attribute...")
        # Add roundIcon after icon
        content = re.sub(
            r'(android:icon="@mipmap/ic_launcher")',
            r'\1\n        android:roundIcon="@mipmap/ic_launcher_round"',
            content
        )
    
    # Write back
    with open(manifest_path, 'w', encoding='utf-8') as f:
        f.write(content)
    
    print("")
    print("[OK] AndroidManifest.xml updated successfully!")
    print("")
    print("Icon attributes added:")
    print("  - android:icon=\"@mipmap/ic_launcher\"")
    print("  - android:roundIcon=\"@mipmap/ic_launcher_round\"")
    
except Exception as e:
    print(f"[FAIL] Error: {e}")
    sys.exit(1)
