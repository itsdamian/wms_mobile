# 安裝 NDK 並完成建置

## 問題確認

✅ **已診斷出問題：APK 缺少 native libraries (.so 檔案)**

這就是為什麼 PDA 顯示 "you can't install the app on your device"

## 解決步驟

### 步驟 1: 安裝 Android NDK ✅ (已完成 Rust targets)

**方法 A: 透過 Android Studio（推薦）**

1. 開啟 Android Studio
2. 點擊 Tools → SDK Manager
3. 切換到 "SDK Tools" 標籤
4. 勾選 "NDK (Side by side)"
5. 點擊 "Apply" 並等待安裝完成

安裝後，NDK 路徑通常在：
```
C:\Users\damia\AppData\Local\Android\Sdk\ndk\26.x.xxxxx
```

**方法 B: 透過 sdkmanager 命令列**

```powershell
# 找到 sdkmanager
$sdkmanager = "$env:LOCALAPPDATA\Android\Sdk\cmdline-tools\latest\bin\sdkmanager.bat"

# 安裝 NDK
& $sdkmanager "ndk;26.1.10909125"
```

### 步驟 2: 設定 NDK 環境變數

安裝完成後，執行：

```powershell
# 找到 NDK 路徑
$ndkPath = Get-ChildItem "$env:LOCALAPPDATA\Android\Sdk\ndk" -Directory | 
           Sort-Object Name -Descending | 
           Select-Object -First 1 -ExpandProperty FullName

# 設定環境變數（當前 session）
$env:ANDROID_NDK_HOME = $ndkPath

# 顯示路徑
Write-Host "NDK Path: $ndkPath"

# 永久設定（可選）
[System.Environment]::SetEnvironmentVariable("ANDROID_NDK_HOME", $ndkPath, "User")
```

### 步驟 3: 建置 Rust libraries

```powershell
cd rust-agent

# 建置 ARM64 (主要架構)
cargo build --target aarch64-linux-android --release

# 建置 ARMv7 (相容舊設備)
cargo build --target armv7-linux-androideabi --release

cd ..
```

### 步驟 4: 複製 libraries 並重新建置 APK

```powershell
# 複製 Rust libraries
.\gradlew copyRustLibs

# 清理並重新建置
.\gradlew clean
.\gradlew assembleRelease
```

### 步驟 5: 驗證並安裝

```powershell
# 驗證 APK 包含 .so 檔案
.\diagnose-and-fix.ps1

# 安裝到 PDA（如果有連接 ADB）
# adb install -r app/build/outputs/apk/release/app-release-unsigned.apk

# 或將 APK 傳到 PDA 上直接安裝
```

## 快速一鍵解決（NDK 安裝後）

如果你已經安裝好 NDK，執行：

```powershell
# 設定 NDK 路徑
$env:ANDROID_NDK_HOME = (Get-ChildItem "$env:LOCALAPPDATA\Android\Sdk\ndk" -Directory | Sort-Object Name -Descending | Select-Object -First 1).FullName

# 完整建置
.\build-release.ps1
```

## 驗證清單

建置完成後，確認：

- [ ] `rust-agent/target/aarch64-linux-android/release/librust_agent.so` 存在
- [ ] `rust-agent/target/armv7-linux-androideabi/release/librust_agent.so` 存在
- [ ] `app/src/main/jniLibs/arm64-v8a/librust_agent.so` 存在
- [ ] `app/src/main/jniLibs/armeabi-v7a/librust_agent.so` 存在
- [ ] APK 包含 lib 目錄（執行 `.\diagnose-and-fix.ps1` 驗證）
- [ ] APK 可以成功安裝到 PDA

## 常見問題

**Q: NDK 安裝後找不到？**
A: 重啟 PowerShell 或執行：
```powershell
$env:ANDROID_NDK_HOME = "C:\Users\damia\AppData\Local\Android\Sdk\ndk\你的版本號"
```

**Q: Rust 建置失敗？**
A: 確認 NDK 環境變數已設定，然後重試

**Q: 還是無法安裝？**
A: 執行 `.\diagnose-and-fix.ps1` 查看詳細診斷
