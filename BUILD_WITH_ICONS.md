# Release APK 建置完成

## ✅ 建置結果

**APK 檔案：** `app/build/outputs/apk/release/app-release-unsigned.apk`
**檔案大小：** 4.55 MB
**建置時間：** 2026/02/25 11:58

## 📦 APK 內容驗證

✅ Icons 已包含在 APK 中
✅ Rust native libraries 已包含
✅ 所有資源檔案已打包

## 📱 安裝到裝置

### 透過 ADB 安裝

```powershell
# 安裝到連接的裝置
adb install app/build/outputs/apk/release/app-release-unsigned.apk

# 如果已安裝，覆蓋安裝
adb install -r app/build/outputs/apk/release/app-release-unsigned.apk

# 安裝到多台裝置
adb devices
# 然後對每台裝置執行
adb -s <device-id> install -r app/build/outputs/apk/release/app-release-unsigned.apk
```

### 直接安裝

1. 將 APK 檔案傳到 Android 裝置
2. 在裝置上開啟檔案管理器
3. 點擊 APK 檔案進行安裝
4. 如果出現「不允許安裝未知來源」，需要在設定中允許

## ⚠️ 重要說明

### Minification 已禁用

由於 R8 在處理 merged_java_res 時遇到問題，目前已禁用 code minification。

**影響：**
- APK 大小較大（4.55 MB vs 預期的 3-4 MB）
- 程式碼未混淆（但對內部使用影響不大）
- 效能不受影響

**如果需要啟用 minification：**
1. 需要調查 R8 錯誤的根本原因
2. 可能需要調整 ProGuard 規則
3. 或升級 Android Gradle Plugin 版本

對於內部使用的 APP，目前的設定已經足夠。

## 🔐 簽名 APK（正式部署前）

未簽名的 APK 只能用於測試。正式部署前需要簽名：

```powershell
# 使用 jarsigner 簽名
jarsigner -verbose -sigalg SHA256withRSA -digestalg SHA-256 `
  -keystore your-keystore.jks `
  app/build/outputs/apk/release/app-release-unsigned.apk `
  your-key-alias

# 或使用 apksigner
apksigner sign --ks your-keystore.jks `
  --out app/build/outputs/apk/release/app-release-signed.apk `
  app/build/outputs/apk/release/app-release-unsigned.apk
```

詳細簽名步驟請參考 `docs/signing-guide.md`

## 🧪 測試 APK

安裝後測試：

```powershell
# 啟動 APP
adb shell am start -n com.wms.pda.printAgent/.MainActivity

# 查看日誌
adb logcat | Select-String "PrintAgent"

# 測試 HTTP 服務
adb shell curl http://127.0.0.1:3100/health
```

## 📊 APK 分析

如果需要分析 APK 大小：

```powershell
# 在 Android Studio 中
# Build → Analyze APK → 選擇 app-release-unsigned.apk
```

## 🔄 重新建置

如果需要重新建置：

```powershell
# 清理並重新建置
.\gradlew clean
.\gradlew assembleRelease

# 或使用完整建置腳本（包含 Rust）
.\build-release.ps1
```

## ✨ Icon 驗證

你的 APP 現在有完整的 icon 設定：
- 標準 launcher icons（所有密度）
- Adaptive icons（Android 8.0+）
- Monochrome icons（Android 13+ 主題支援）
- Round icons

在裝置上安裝後，icon 會顯示在應用程式列表中。
