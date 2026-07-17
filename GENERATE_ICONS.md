# 快速產生 Android Icons

## 最簡單的方法：使用 Android Asset Studio（推薦）

### 步驟：

1. **訪問線上工具**
   
   開啟瀏覽器前往：https://icon.kitchen/

2. **上傳你的 Logo**
   
   - 點擊 "Foreground" 區域
   - 選擇 "Image" 標籤
   - 上傳 `app/src/main/res/logo.svg`

3. **調整設定**
   
   - Padding: 調整到你喜歡的大小（建議 10-20%）
   - Background: 選擇背景顏色（目前設定為 #3DDC84）
   - Shape: 選擇 icon 形狀（建議 Circle 或 Square）

4. **下載 ZIP 檔案**
   
   - 點擊右上角的 "Download" 按鈕
   - 會下載一個包含所有尺寸的 ZIP 檔案

5. **解壓縮並複製檔案**
   
   ```powershell
   # 解壓縮下載的 ZIP 檔案
   Expand-Archive -Path "下載的檔案.zip" -DestinationPath "temp-icons"
   
   # 複製所有 mipmap 資料夾到專案
   Copy-Item -Path "temp-icons/res/mipmap-*" -Destination "app/src/main/res/" -Recurse -Force
   
   # 清理暫存檔案
   Remove-Item -Path "temp-icons" -Recurse -Force
   ```

6. **驗證檔案**
   
   ```powershell
   Get-ChildItem app/src/main/res/mipmap-* -Recurse -Filter "*.png"
   ```

7. **重新建置 APP**
   
   ```powershell
   .\gradlew assembleRelease
   ```

## 已完成的設定

✅ AndroidManifest.xml 已更新，包含：
   - `android:icon="@mipmap/ic_launcher"`
   - `android:roundIcon="@mipmap/ic_launcher_round"`

✅ Adaptive icon XML 配置已建立：
   - `app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml`
   - `app/src/main/res/mipmap-anydpi-v26/ic_launcher_round.xml`

✅ Mipmap 目錄結構已建立

## 需要的檔案清單

完成後，你應該有以下檔案：

```
app/src/main/res/
├── mipmap-mdpi/
│   ├── ic_launcher.png (48x48)
│   └── ic_launcher_foreground.png (108x108)
├── mipmap-hdpi/
│   ├── ic_launcher.png (72x72)
│   └── ic_launcher_foreground.png (162x162)
├── mipmap-xhdpi/
│   ├── ic_launcher.png (96x96)
│   └── ic_launcher_foreground.png (216x216)
├── mipmap-xxhdpi/
│   ├── ic_launcher.png (144x144)
│   └── ic_launcher_foreground.png (324x324)
├── mipmap-xxxhdpi/
│   ├── ic_launcher.png (192x192)
│   └── ic_launcher_foreground.png (432x432)
└── mipmap-anydpi-v26/
    ├── ic_launcher.xml
    └── ic_launcher_round.xml
```

## 替代方案

如果你已經有 PNG 版本的 logo，可以使用：
```powershell
python simple-icon-converter.py
```

這個腳本會自動將 PNG 調整成所有需要的尺寸。
