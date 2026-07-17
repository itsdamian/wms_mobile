# 藍牙標籤機連接問題排查指南

## 問題：Web 顯示列印成功，但標籤機沒有反應

### 可能的原因和解決方案

#### 1. 藍牙未實際連接

**症狀：**
- Web 返回成功訊息
- 但標籤機沒有任何反應
- 日誌顯示 "BT_DISCONNECTED" 錯誤

**檢查步驟：**

1. **確認標籤機已開機**
   - 檢查標籤機電源指示燈
   - 確認標籤機有足夠電量

2. **確認藍牙已配對**
   ```
   Android 設置 > 藍牙 > 已配對的設備
   ```
   - 查找你的標籤機（例如：ZT411, ZD420 等）
   - 如果未配對，點擊配對
   - 記下 MAC 地址（格式：XX:XX:XX:XX:XX:XX）

3. **驗證 MAC 地址配置**
   
   檢查 `app/src/main/assets/config.json`:
   ```json
   {
     "bluetooth_device_mac": "DC:0D:30:EF:00:DB"
   }
   ```
   
   確認這個 MAC 地址與標籤機的實際 MAC 地址一致。

4. **檢查藍牙權限**
   
   在 `app/src/main/AndroidManifest.xml` 中應該有：
   ```xml
   <uses-permission android:name="android.permission.BLUETOOTH" />
   <uses-permission android:name="android.permission.BLUETOOTH_ADMIN" />
   <uses-permission android:name="android.permission.BLUETOOTH_CONNECT" />
   <uses-permission android:name="android.permission.BLUETOOTH_SCAN" />
   ```
   
   在 Android 12+ 上，需要在運行時授予權限。

#### 2. JNI 橋接未正確初始化

**症狀：**
- 日誌顯示 "JavaVM not initialized"
- 或 "Failed to find BluetoothJniBridge class"

**解決方案：**

1. **重新編譯 Rust 代碼**
   ```powershell
   cd rust-agent
   cargo build --release --target aarch64-linux-android
   ```

2. **確認 JNI 類存在**
   檢查以下文件是否存在：
   - `app/src/main/java/com/wms/pda/printAgent/BluetoothJniBridge.kt`
   - `app/src/main/java/com/wms/pda/printAgent/BluetoothPrinterManager.kt`

3. **重新構建 APK**
   ```powershell
   .\gradlew assembleRelease
   ```

#### 3. 藍牙連接超時

**症狀：**
- 連接嘗試很慢
- 最終超時失敗

**解決方案：**

1. **減少藍牙干擾**
   - 關閉其他藍牙設備
   - 靠近標籤機

2. **重啟藍牙**
   ```
   Android 設置 > 藍牙 > 關閉 > 開啟
   ```

3. **重新配對設備**
   - 取消配對標籤機
   - 重新搜索並配對

#### 4. 標籤機不支持 SPP 協議

**症狀：**
- 配對成功但無法連接
- 日誌顯示 "Failed to create RFCOMM socket"

**解決方案：**

1. **確認標籤機支持 SPP (Serial Port Profile)**
   - 查看標籤機規格
   - 大多數 Zebra 標籤機支持 SPP

2. **檢查標籤機藍牙模式**
   - 某些標籤機需要在設置中啟用 SPP 模式

#### 5. 數據格式問題

**症狀：**
- 連接成功
- 數據發送成功
- 但標籤機不列印

**解決方案：**

1. **確認使用正確的命令格式**
   
   對於 Zebra 標籤機，使用 ZPL 格式：
   ```
   ^XA
   ^FO50,50
   ^ADN,36,20
   ^FD測試列印^FS
   ^XZ
   ```

2. **測試簡單命令**
   ```powershell
   # 使用 test-print.html 測試
   # 或使用 PowerShell
   $body = @{
       command = "^XA^FO50,50^ADN,36,20^FDTest^FS^XZ"
   } | ConvertTo-Json
   
   Invoke-RestMethod -Uri "http://localhost:3100/print" -Method Post -Body $body -ContentType "application/json"
   ```

### 診斷工具

#### 1. 查看 Logcat 日誌

```powershell
adb logcat | Select-String "Bluetooth|RustAgent|PrintAgent"
```

關鍵日誌標籤：
- `BluetoothPrinterMgr`: 藍牙管理器日誌
- `BluetoothJniBridge`: JNI 橋接日誌
- `RustAgentService`: Rust 服務日誌

#### 2. 使用測試腳本

```powershell
.\test-bluetooth-connection.ps1
```

這個腳本會：
- 檢查服務狀態
- 測試列印請求
- 顯示詳細錯誤訊息

#### 3. 使用測試網頁

打開 `test-print.html` 在瀏覽器中：
1. 點擊 "檢查健康狀態"
2. 點擊 "測試列印"
3. 查看返回的錯誤訊息

### 常見錯誤碼

| 錯誤碼 | 說明 | 解決方案 |
|--------|------|----------|
| `BT_DISCONNECTED` | 藍牙未連接 | 檢查配對和 MAC 地址 |
| `BT_DEVICE_NOT_FOUND` | 找不到設備 | 確認設備已配對 |
| `BT_PERMISSION_DENIED` | 權限被拒絕 | 授予藍牙權限 |
| `BT_SEND_FAILED` | 發送失敗 | 檢查連接穩定性 |
| `BT_INVALID_ADDRESS` | MAC 地址無效 | 檢查地址格式 |
| `BT_JNI_ERROR` | JNI 調用失敗 | 重新編譯和安裝 |

### 完整檢查清單

- [ ] 標籤機已開機
- [ ] 標籤機已在 Android 設置中配對
- [ ] MAC 地址在 config.json 中正確配置
- [ ] 藍牙權限已授予
- [ ] App 已重新安裝最新版本
- [ ] Rust Agent 服務正在運行
- [ ] 可以訪問 http://localhost:3100/health
- [ ] Logcat 沒有顯示 JNI 錯誤
- [ ] 標籤機在藍牙範圍內（< 10 米）
- [ ] 使用正確的命令格式（ZPL 或 ESC/POS）

### 進階調試

#### 啟用詳細日誌

在啟動 App 前設置環境變量：
```kotlin
// 在 MainActivity.kt 中
System.setProperty("RUST_LOG", "debug")
```

#### 手動測試藍牙連接

創建測試 Activity：
```kotlin
val manager = BluetoothPrinterManager.getInstance()
val connected = manager.connect("DC:0D:30:EF:00:DB")
Log.d("Test", "Connected: $connected")

if (connected) {
    val success = manager.writeText("^XA^FO50,50^FDTest^FS^XZ")
    Log.d("Test", "Write success: $success")
}
```

### 獲取幫助

如果以上步驟都無法解決問題，請收集以下信息：

1. **設備信息**
   - Android 版本
   - 標籤機型號
   - 藍牙版本

2. **日誌**
   ```powershell
   adb logcat -d > logcat.txt
   ```

3. **配置文件**
   - `app/src/main/assets/config.json`
   - 藍牙配對列表截圖

4. **測試結果**
   - `test-bluetooth-connection.ps1` 的輸出
   - `test-print.html` 的錯誤訊息
