# Android Icon 設定說明

## ✅ 已完成的設定

我已經幫你完成以下設定：

1. **AndroidManifest.xml 已更新**
   - 加入了 `android:icon="@mipmap/ic_launcher"`
   - 加入了 `android:roundIcon="@mipmap/ic_launcher_round"`

2. **Adaptive Icon XML 已建立**
   - `app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml`
   - `app/src/main/res/mipmap-anydpi-v26/ic_launcher_round.xml`

3. **Mipmap 目錄結構已建立**
   - mipmap-mdpi, hdpi, xhdpi, xxhdpi, xxxhdpi

---

## 📝 接下來你需要做的（3 分鐘）

### 步驟 1: 產生 Icon 圖片

訪問 **Icon Kitchen**（最簡單的方法）：
```
https://icon.kitchen/
```

1. 點擊 "Foreground" → "Image" → 上傳 `app/src/main/res/logo.svg`
2. 調整 Padding（建議 15%）
3. 設定 Background 顏色為 `#3DDC84`（或你想要的顏色）
4. 點擊右上角 "Download" 下載 ZIP

### 步驟 2: 安裝 Icons

下載完成後，在 PowerShell 執行：

```powershell
.\install-icons-from-zip.ps1
```

這個腳本會：
- 自動找到你剛下載的 ZIP 檔案
- 解壓縮並複製所有 icon 到正確位置
- 驗證安裝是否成功

### 步驟 3: 重新建置 APP

```powershell
.\gradlew assembleRelease
```

---

## 🎨 自訂背景顏色

如果你想改變 icon 的背景顏色，編輯：
```
app/src/main/res/values/ic_launcher_background.xml
```

將 `#3DDC84` 改成你想要的顏色代碼。

---

## 📱 安裝到裝置

建置完成後：

```powershell
adb install -r app/build/outputs/apk/release/app-release-unsigned.apk
```

---

## ❓ 常見問題

**Q: 為什麼不能直接轉換 SVG？**
A: Windows 上的 Python SVG 轉換需要額外的系統函式庫（Cairo），安裝較複雜。使用線上工具更快更簡單。

**Q: 我可以用其他線上工具嗎？**
A: 可以，但 Icon Kitchen 會自動產生所有 Android 需要的尺寸和格式，最方便。

**Q: 如果我已經有 PNG 檔案怎麼辦？**
A: 將 PNG 檔案（建議 512x512px）放在專案根目錄命名為 `logo.png`，然後執行：
```powershell
python simple-icon-converter.py
```

**Q: Icon 看起來太小或太大？**
A: 在 Icon Kitchen 中調整 Padding 參數，或重新上傳更大/更小的 logo。

---

## 🔍 驗證 Icon

建置後檢查 APK 內容：

```powershell
# 解壓 APK
Expand-Archive app/build/outputs/apk/release/app-release-unsigned.apk -DestinationPath temp-check -Force

# 檢查 icon 檔案
Get-ChildItem temp-check/res -Recurse -Filter "*launcher*" | Select-Object FullName

# 清理
Remove-Item temp-check -Recurse -Force
```

---

## 📞 需要幫助？

如果遇到問題，請提供：
- 錯誤訊息
- 執行的命令
- 你使用的方法（Icon Kitchen / 手動 / 其他）
