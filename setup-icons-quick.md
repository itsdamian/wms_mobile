# 快速設定 Android Icon - 完整指南

## 🎯 目前狀態

✅ **已完成：**
- AndroidManifest.xml 已更新，包含 icon 設定
- Adaptive icon XML 配置已建立
- Mipmap 目錄結構已建立

⏳ **待完成：**
- 產生 PNG 圖片檔案

---

## 🚀 最快速的方法（推薦）

### 使用 Android Icon Kitchen

這是最簡單且最專業的方法，只需 3 分鐘：

1. **開啟瀏覽器**
   ```
   https://icon.kitchen/
   ```

2. **上傳 Logo**
   - 點擊 "Foreground" 區域
   - 選擇 "Image" 標籤
   - 上傳檔案：`app/src/main/res/logo.svg`

3. **調整設定**
   - **Padding**: 10-20%（讓 logo 不會太滿）
   - **Background**: 選擇 "Color" 並輸入 `#3DDC84`（或你想要的顏色）
   - **Shape**: 選擇你喜歡的形狀（Circle、Square、Rounded Square 等）

4. **下載並安裝**
   - 點擊右上角 "Download" 按鈕
   - 下載 ZIP 檔案（通常叫 `icon-kitchen.zip`）

5. **解壓縮並複製到專案**
   
   在 PowerShell 中執行：
   ```powershell
   # 假設下載的檔案在 Downloads 資料夾
   $zipPath = "$env:USERPROFILE\Downloads\icon-kitchen.zip"
   
   # 解壓縮
   Expand-Archive -Path $zipPath -DestinationPath "temp-icons" -Force
   
   # 複製 mipmap 資料夾
   Copy-Item -Path "temp-icons/android/res/mipmap-*" -Destination "app/src/main/res/" -Recurse -Force
   
   # 清理
   Remove-Item -Path "temp-icons" -Recurse -Force
   
   Write-Host "Icons installed successfully!" -ForegroundColor Green
   ```

6. **驗證並重新建置**
   ```powershell
   # 檢查檔案
   Get-ChildItem app/src/main/res/mipmap-* -Recurse -Filter "*.png"
   
   # 重新建置
   .\gradlew assembleRelease
   ```

---

## 📋 需要的檔案清單

完成後，你應該有這些檔案：

```
app/src/main/res/
├── mipmap-mdpi/
│   ├── ic_launcher.png
│   └── ic_launcher_foreground.png
├── mipmap-hdpi/
│   ├── ic_launcher.png
│   └── ic_launcher_foreground.png
├── mipmap-xhdpi/
│   ├── ic_launcher.png
│   └── ic_launcher_foreground.png
├── mipmap-xxhdpi/
│   ├── ic_launcher.png
│   └── ic_launcher_foreground.png
├── mipmap-xxxhdpi/
│   ├── ic_launcher.png
│   └── ic_launcher_foreground.png
└── mipmap-anydpi-v26/
    ├── ic_launcher.xml ✅
    └── ic_launcher_round.xml ✅
```

---

## 🔧 替代方法

### 方法 2: 手動轉換（如果你有圖片編輯軟體）

如果你有 Photoshop、GIMP 或其他圖片編輯軟體：

1. 開啟 `app/src/main/res/logo.svg`
2. 匯出成以下尺寸的 PNG：
   - 48x48, 72x72, 96x96, 144x144, 192x192（標準 icon）
   - 108x108, 162x162, 216x216, 324x324, 432x432（foreground icon）
3. 依照上面的目錄結構放置檔案

### 方法 3: 線上轉換器 + Python 腳本

1. 訪問：https://cloudconvert.com/svg-to-png
2. 上傳 `logo.svg`，轉換成 512x512px 的 PNG
3. 儲存為 `logo.png`（放在專案根目錄）
4. 執行：`python simple-icon-converter.py`

---

## ✅ 驗證 Icon 是否正確安裝

建置完成後：

```powershell
# 檢查 APK 內容
$apkPath = "app/build/outputs/apk/release/app-release-unsigned.apk"
Expand-Archive -Path $apkPath -DestinationPath "temp-apk" -Force
Get-ChildItem temp-apk/res -Recurse -Filter "*launcher*"
Remove-Item -Path "temp-apk" -Recurse -Force
```

---

## 🎨 修改背景顏色

如果你想改變 icon 的背景顏色，編輯：
```
app/src/main/res/values/ic_launcher_background.xml
```

將 `#3DDC84` 改成你想要的顏色。

---

## 💡 提示

- Icon Kitchen 會自動產生所有需要的尺寸和格式
- 它還會產生 adaptive icons，在不同 Android 版本上都能正常顯示
- 下載的 ZIP 檔案包含完整的 res 資料夾結構，直接複製即可
