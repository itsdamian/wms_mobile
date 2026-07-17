# Android Icon 設定指南

## 方法一：使用線上工具（推薦，最簡單）

### 步驟 1: 轉換 SVG 到 PNG

使用線上工具轉換 `app/src/main/res/logo.svg`：

**推薦工具：**
- https://cloudconvert.com/svg-to-png
- https://svgtopng.com/
- https://convertio.co/svg-png/

### 步驟 2: 產生所需尺寸

你需要產生以下尺寸的 PNG 檔案：

#### 標準 Launcher Icons (ic_launcher.png)
- 48x48px → `app/src/main/res/mipmap-mdpi/ic_launcher.png`
- 72x72px → `app/src/main/res/mipmap-hdpi/ic_launcher.png`
- 96x96px → `app/src/main/res/mipmap-xhdpi/ic_launcher.png`
- 144x144px → `app/src/main/res/mipmap-xxhdpi/ic_launcher.png`
- 192x192px → `app/src/main/res/mipmap-xxxhdpi/ic_launcher.png`

#### Foreground Icons for Adaptive Icons (ic_launcher_foreground.png)
- 108x108px → `app/src/main/res/mipmap-mdpi/ic_launcher_foreground.png`
- 162x162px → `app/src/main/res/mipmap-hdpi/ic_launcher_foreground.png`
- 216x216px → `app/src/main/res/mipmap-xhdpi/ic_launcher_foreground.png`
- 324x324px → `app/src/main/res/mipmap-xxhdpi/ic_launcher_foreground.png`
- 432x432px → `app/src/main/res/mipmap-xxxhdpi/ic_launcher_foreground.png`

### 步驟 3: 更新 AndroidManifest.xml

已經為你準備好了，執行以下命令即可更新：

```powershell
python update-manifest-icon.py
```

或手動在 `app/src/main/AndroidManifest.xml` 的 `<application>` 標籤中加入：
```xml
android:icon="@mipmap/ic_launcher"
android:roundIcon="@mipmap/ic_launcher_round"
```

---

## 方法二：使用 Android Asset Studio（推薦，自動化）

1. 訪問：https://romannurik.github.io/AndroidAssetStudio/icons-launcher.html
2. 上傳你的 `logo.svg`
3. 調整設定（padding、背景色等）
4. 下載生成的 ZIP 檔案
5. 解壓縮並將所有 `res/` 資料夾內容複製到 `app/src/main/res/`

---

## 方法三：安裝 ImageMagick（命令列工具）

### 安裝 ImageMagick

1. 下載：https://imagemagick.org/script/download.php#windows
2. 執行安裝程式
3. 確保勾選 "Add to PATH"
4. 重啟 PowerShell

### 執行轉換

```powershell
.\convert-icon.ps1
```

---

## 方法四：安裝 Inkscape（專業工具）

### 安裝 Inkscape

1. 下載：https://inkscape.org/release/
2. 執行安裝程式
3. 重啟 PowerShell

### 執行轉換

```powershell
.\convert-icon.ps1
```

---

## 驗證 Icon 設定

建置完成後，檢查 APK 是否包含 icon：

```powershell
# 解壓 APK 並檢查
Expand-Archive app/build/outputs/apk/release/app-release-unsigned.apk -DestinationPath temp-apk
Get-ChildItem temp-apk/res -Recurse -Filter "ic_launcher*"
```

---

## 目前狀態

✅ 已建立 mipmap 目錄結構
✅ 已建立 adaptive icon XML 配置
⏳ 需要產生 PNG 圖片檔案
⏳ 需要更新 AndroidManifest.xml

## 背景顏色

目前的 icon 背景色設定為 `#3DDC84`（綠色）。
如需修改，編輯 `app/src/main/res/values/ic_launcher_background.xml`
