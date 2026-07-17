# APK Signing Guide

This guide explains how to sign the release APK for distribution.

## Why Sign APKs?

Android requires all APKs to be digitally signed before they can be installed on devices. The signature:
- Verifies the app's authenticity
- Ensures the app hasn't been tampered with
- Allows updates to be installed

## Creating a Keystore

### Step 1: Generate a Keystore

```bash
keytool -genkey -v -keystore wms-pda-release.jks \
  -keyalg RSA -keysize 2048 -validity 10000 \
  -alias wms-pda-key
```

You'll be prompted for:
- Keystore password (remember this!)
- Key password (can be same as keystore password)
- Your name and organization details

### Step 2: Secure the Keystore

⚠️ **IMPORTANT**: Keep your keystore file and passwords secure!
- Store the keystore in a secure location
- Never commit it to version control
- Back it up securely
- If lost, you cannot update your app

## Signing the APK

### Method 1: Using jarsigner (Command Line)

```bash
# Sign the APK
jarsigner -verbose -sigalg SHA256withRSA -digestalg SHA-256 \
  -keystore wms-pda-release.jks \
  app/build/outputs/apk/release/app-release-unsigned.apk \
  wms-pda-key

# Verify the signature
jarsigner -verify -verbose -certs \
  app/build/outputs/apk/release/app-release-unsigned.apk
```

### Method 2: Using apksigner (Recommended)

```bash
# Sign the APK
apksigner sign --ks wms-pda-release.jks \
  --ks-key-alias wms-pda-key \
  --out app-release-signed.apk \
  app/build/outputs/apk/release/app-release-unsigned.apk

# Verify the signature
apksigner verify app-release-signed.apk
```

### Method 3: Configure Gradle (Automated)

Add signing configuration to `app/build.gradle.kts`:

```kotlin
android {
    signingConfigs {
        create("release") {
            storeFile = file("path/to/wms-pda-release.jks")
            storePassword = System.getenv("KEYSTORE_PASSWORD")
            keyAlias = "wms-pda-key"
            keyPassword = System.getenv("KEY_PASSWORD")
        }
    }
    
    buildTypes {
        release {
            signingConfig = signingConfigs.getByName("release")
            isMinifyEnabled = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
    }
}
```

Then set environment variables:

```powershell
# Windows
$env:KEYSTORE_PASSWORD = "your-keystore-password"
$env:KEY_PASSWORD = "your-key-password"

# Linux/macOS
export KEYSTORE_PASSWORD="your-keystore-password"
export KEY_PASSWORD="your-key-password"
```

Build signed APK:

```bash
./gradlew assembleRelease
```

## Zipalign (Optimization)

After signing, optimize the APK with zipalign:

```bash
zipalign -v -p 4 app-release-signed.apk app-release-final.apk
```

This optimizes the APK for faster loading on devices.

## Complete Signing Script

### Windows (PowerShell)

```powershell
# sign-apk.ps1
param(
    [Parameter(Mandatory=$true)]
    [string]$KeystorePath,
    
    [Parameter(Mandatory=$true)]
    [string]$KeyAlias,
    
    [string]$InputApk = "app\build\outputs\apk\release\app-release-unsigned.apk",
    [string]$OutputApk = "app-release-signed.apk"
)

# Sign
apksigner sign --ks $KeystorePath `
  --ks-key-alias $KeyAlias `
  --out $OutputApk `
  $InputApk

# Verify
apksigner verify $OutputApk

if ($LASTEXITCODE -eq 0) {
    Write-Host "✓ APK signed and verified successfully" -ForegroundColor Green
    Write-Host "Output: $OutputApk"
} else {
    Write-Host "✗ Signing failed" -ForegroundColor Red
    exit 1
}
```

Usage:
```powershell
.\sign-apk.ps1 -KeystorePath "wms-pda-release.jks" -KeyAlias "wms-pda-key"
```

### Linux/macOS (Bash)

```bash
#!/bin/bash
# sign-apk.sh

KEYSTORE_PATH="$1"
KEY_ALIAS="$2"
INPUT_APK="${3:-app/build/outputs/apk/release/app-release-unsigned.apk}"
OUTPUT_APK="${4:-app-release-signed.apk}"

if [ -z "$KEYSTORE_PATH" ] || [ -z "$KEY_ALIAS" ]; then
    echo "Usage: $0 <keystore-path> <key-alias> [input-apk] [output-apk]"
    exit 1
fi

# Sign
apksigner sign --ks "$KEYSTORE_PATH" \
  --ks-key-alias "$KEY_ALIAS" \
  --out "$OUTPUT_APK" \
  "$INPUT_APK"

# Verify
apksigner verify "$OUTPUT_APK"

if [ $? -eq 0 ]; then
    echo "✓ APK signed and verified successfully"
    echo "Output: $OUTPUT_APK"
else
    echo "✗ Signing failed"
    exit 1
fi
```

Usage:
```bash
chmod +x sign-apk.sh
./sign-apk.sh wms-pda-release.jks wms-pda-key
```

## Installing the Signed APK

```bash
# Install on connected device
adb install app-release-signed.apk

# Install and replace existing app
adb install -r app-release-signed.apk

# Install on specific device
adb -s <device-id> install app-release-signed.apk
```

## Troubleshooting

### Error: "jarsigner not found"

Install Java JDK and ensure it's in your PATH:
```bash
# Check Java installation
java -version
javac -version
```

### Error: "apksigner not found"

apksigner is part of Android SDK Build Tools. Install via Android Studio SDK Manager or:
```bash
# Add to PATH (adjust version as needed)
export PATH="$ANDROID_HOME/build-tools/34.0.0:$PATH"
```

### Error: "Keystore was tampered with"

The keystore password is incorrect. Double-check your password.

### Error: "Certificate expired"

Your signing certificate has expired. You'll need to create a new keystore and release as a new app.

## Best Practices

1. **Use Strong Passwords**: Use long, random passwords for keystore and key
2. **Backup Keystore**: Store backups in multiple secure locations
3. **Document Passwords**: Keep passwords in a secure password manager
4. **Separate Keys**: Use different keys for debug and release builds
5. **Validity Period**: Create keys with long validity (25+ years)
6. **Version Control**: Never commit keystores to git (add to .gitignore)

## CI/CD Integration

For automated builds, store keystore and passwords securely:

### GitHub Actions Example

```yaml
- name: Sign APK
  env:
    KEYSTORE_PASSWORD: ${{ secrets.KEYSTORE_PASSWORD }}
    KEY_PASSWORD: ${{ secrets.KEY_PASSWORD }}
  run: |
    echo "${{ secrets.KEYSTORE_BASE64 }}" | base64 -d > keystore.jks
    ./gradlew assembleRelease
```

### GitLab CI Example

```yaml
sign_apk:
  script:
    - echo "$KEYSTORE_BASE64" | base64 -d > keystore.jks
    - export KEYSTORE_PASSWORD=$KEYSTORE_PASSWORD
    - export KEY_PASSWORD=$KEY_PASSWORD
    - ./gradlew assembleRelease
  artifacts:
    paths:
      - app/build/outputs/apk/release/
```

## References

- [Android App Signing Documentation](https://developer.android.com/studio/publish/app-signing)
- [apksigner Documentation](https://developer.android.com/studio/command-line/apksigner)
- [jarsigner Documentation](https://docs.oracle.com/javase/8/docs/technotes/tools/windows/jarsigner.html)
