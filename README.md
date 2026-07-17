# PDA Local Print Agent

去中心化 WMS 列印方案 - Android 應用程式與 Rust 本地代理服務

## 概述

本專案為一套基於去中心化架構的倉儲管理系統 (WMS) 列印方案，讓 PDA 能夠在不經過後端隊列的情況下，透過本地端服務直接驅動藍芽標籤機。系統由兩個核心模組組成：

1. **Android App (WebView 容器)** - 提供 WebView 環境並託管 Rust 本地代理服務
2. **Rust Local Print Agent** - 本地 HTTP 服務，負責接收列印請求並透過藍芽傳送至標籤機

此方案實現極低延遲（< 500ms）與高擴展性，每台 PDA 獨立運作，無需依賴中央化的列印隊列系統。

## 快速開始

### 安裝

1. 下載最新的 APK 檔案
2. 在 PDA 上安裝：`adb install app-release-signed.apk`
3. 啟動應用並授予藍芽權限
4. 配對藍芽標籤機
5. 開始使用

### 基本使用

應用啟動後會自動：
- 載入 WMS 前端介面
- 啟動本地列印代理服務（前台服務）
- 連接至已配對的藍芽標籤機

從 WMS 前端發送列印請求：

```javascript
fetch('http://127.0.0.1:3100/print', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    command: '^XA^FO50,50^ADN,36,20^FDHello World^FS^XZ'
  })
});
```

## 專案結構

```
.
├── app/                          # Android 應用程式
│   ├── src/main/
│   │   ├── java/com/wms/pda/printAgent/
│   │   │   ├── MainActivity.kt           # WebView 容器
│   │   │   ├── RustAgentService.kt       # 前台服務
│   │   │   ├── PermissionManager.kt      # 權限管理
│   │   │   ├── ConfigManager.kt          # 配置管理
│   │   │   └── RustAgent.kt              # JNI 接口
│   │   ├── res/                          # Android 資源
│   │   ├── jniLibs/                      # Rust .so 檔案
│   │   └── AndroidManifest.xml
│   ├── src/test/                         # 單元測試
│   ├── src/androidTest/                  # 整合測試
│   ├── build.gradle.kts                  # App 建置腳本
│   └── proguard-rules.pro
│
├── rust-agent/                   # Rust 本地代理服務
│   ├── src/
│   │   ├── lib.rs                        # JNI 入口點
│   │   ├── server.rs                     # HTTP 伺服器
│   │   ├── bluetooth.rs                  # 藍芽管理
│   │   ├── models.rs                     # 資料模型
│   │   ├── middleware.rs                 # 安全中間件
│   │   ├── queue.rs                      # 請求佇列
│   │   ├── error.rs                      # 錯誤處理
│   │   ├── logging.rs                    # 日誌系統
│   │   └── config.rs                     # 配置管理
│   ├── tests/                            # 測試
│   ├── .cargo/config.toml                # 交叉編譯配置
│   ├── Cargo.toml                        # Rust 專案配置
│   └── build.rs                          # 建置腳本
│
├── docs/                         # 文件
│   ├── api-documentation.md              # API 文件
│   ├── configuration.md                  # 配置指南
│   ├── troubleshooting.md                # 故障排除
│   ├── testing-guide.md                  # 測試指南
│   ├── deployment-checklist.md           # 部署檢查清單
│   ├── signing-guide.md                  # 簽名指南
│   └── build-verification.md             # 建置驗證
│
├── build-release.ps1                     # 完整建置腳本
├── config.example.json                   # 配置範例
├── build.gradle.kts                      # 根建置腳本
├── settings.gradle.kts
└── gradle.properties
```

## 系統需求

### 執行環境
- **Android**: 8.0 (API 26) 或更新版本
- **架構**: ARM64 (aarch64) 或 ARMv7
- **記憶體**: 最少 50MB 可用記憶體
- **藍芽**: 支援 Bluetooth SPP (Serial Port Profile)
- **網路**: 需要網路連線以載入 WMS 前端

### 開發環境

#### Android 開發
- Android Studio Arctic Fox 或更新版本
- Android SDK 26-34
- Kotlin 1.9.20+
- Gradle 8.2+
- JDK 11+

#### Rust 開發
- Rust 1.70+ (安裝: https://rustup.rs/)
- Android NDK r25c 或更新版本
- Cargo

#### Android 交叉編譯目標
```bash
rustup target add aarch64-linux-android
rustup target add armv7-linux-androideabi
```

## 建置指引

### 快速建置（推薦）

使用提供的建置腳本：

```powershell
# Windows
.\build-release.ps1

# 或分步驟建置
.\rust-agent\verify-build-env.ps1  # 驗證環境
.\rust-agent\build-android.ps1     # 建置 Rust
.\gradlew assembleRelease          # 建置 Android
```

### 手動建置

#### 1. 設定環境變數

**Windows (PowerShell)**:
```powershell
$env:ANDROID_NDK_HOME = "C:\Users\YourName\AppData\Local\Android\Sdk\ndk\25.2.9519653"
```

**Linux/Mac**:
```bash
export ANDROID_NDK_HOME=/path/to/android-ndk
export PATH=$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin:$PATH
```

#### 2. 驗證建置環境

```bash
cd rust-agent
.\verify-build-env.ps1  # Windows
# 或
./verify-build-env.sh   # Linux/Mac
```

#### 3. 建置 Rust 函式庫

```bash
cd rust-agent

# ARM64 (主要目標)
cargo build --release --target aarch64-linux-android

# ARMv7 (相容舊設備)
cargo build --release --target armv7-linux-androideabi
```

建置產物位於：
- `target/aarch64-linux-android/release/librust_agent.so`
- `target/armv7-linux-androideabi/release/librust_agent.so`

#### 4. 建置 Android APK

```bash
# 返回專案根目錄
cd ..

# 清理舊建置
.\gradlew clean

# 建置 Release APK
.\gradlew assembleRelease
```

APK 位於：`app/build/outputs/apk/release/app-release-unsigned.apk`

#### 5. 簽名 APK（生產環境）

參考 [docs/signing-guide.md](docs/signing-guide.md) 進行 APK 簽名。

### 建置驗證

```bash
# 檢查 APK 內容
unzip -l app/build/outputs/apk/release/app-release-unsigned.apk | grep librust_agent.so

# 應該看到：
# lib/arm64-v8a/librust_agent.so
# lib/armeabi-v7a/librust_agent.so

# 檢查 APK 大小（應 < 20MB）
ls -lh app/build/outputs/apk/release/app-release-unsigned.apk
```

## 配置

### 配置檔案位置

配置檔案 `config.json` 儲存於應用程式私有目錄：
```
/data/data/com.wms.pda.printAgent/files/config.json
```

### 配置範例

複製 `config.example.json` 並修改：

```json
{
  "wms_frontend_url": "https://wms.example.com",
  "rust_agent_port": 3100,
  "bluetooth_device_mac": "00:11:22:33:44:55",
  "auto_reconnect": true,
  "max_reconnect_attempts": 5,
  "log_level": "info",
  "request_timeout_secs": 3
}
```

### 配置欄位說明

| 欄位 | 類型 | 預設值 | 說明 |
|------|------|--------|------|
| `wms_frontend_url` | String | - | WMS 前端 URL |
| `rust_agent_port` | Integer | 3100 | HTTP 服務埠號 |
| `bluetooth_device_mac` | String | null | 藍芽標籤機 MAC 位址 |
| `auto_reconnect` | Boolean | true | 自動重連 |
| `max_reconnect_attempts` | Integer | 5 | 最大重連次數 |
| `log_level` | String | "info" | 日誌等級 (trace/debug/info/warn/error) |
| `request_timeout_secs` | Integer | 3 | 請求逾時秒數 |

詳細配置說明請參考 [docs/configuration.md](docs/configuration.md)

### 熱重載

Rust 代理服務支援配置熱重載，修改 `config.json` 後會在 5 秒內自動生效，無需重啟應用。

## 測試

### 執行所有測試

```bash
# Rust 測試
cd rust-agent
cargo test --release

# Android 單元測試
.\gradlew test

# Android 整合測試（需連接設備）
.\gradlew connectedAndroidTest
```

### 測試覆蓋率

```bash
# Rust 測試覆蓋率
cargo tarpaulin --out Html

# Android 測試覆蓋率
.\gradlew jacocoTestReport
```

詳細測試指南請參考 [docs/testing-guide.md](docs/testing-guide.md)

## API 使用

### 健康檢查

```javascript
const response = await fetch('http://127.0.0.1:3100/health');
const data = await response.json();
console.log(data.status); // "ok"
```

### 列印標籤

```javascript
const response = await fetch('http://127.0.0.1:3100/print', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    command: '^XA^FO50,50^ADN,36,20^FDHello World^FS^XZ',
    priority: 'normal'
  })
});

const result = await response.json();
if (result.success) {
  console.log('Print job ID:', result.job_id);
} else {
  console.error('Print failed:', result.message);
}
```

完整 API 文件請參考 [docs/api-documentation.md](docs/api-documentation.md)

## 部署

### 部署前檢查

使用部署檢查清單確保所有步驟完成：
- [docs/deployment-checklist.md](docs/deployment-checklist.md)

### 安裝到設備

```bash
# 透過 ADB 安裝
adb install app-release-signed.apk

# 安裝並替換現有版本
adb install -r app-release-signed.apk

# 安裝到多台設備
for device in $(adb devices | grep device | cut -f1); do
  adb -s $device install -r app-release-signed.apk
done
```

### 驗證安裝

```bash
# 檢查應用已安裝
adb shell pm list packages | grep com.wms.pda.printAgent

# 啟動應用
adb shell am start -n com.wms.pda.printAgent/.MainActivity

# 檢查服務狀態
adb shell dumpsys activity services com.wms.pda.printAgent
```

## 故障排除

### 常見問題

**應用無法啟動**
- 檢查 Android 版本 >= 8.0
- 確認已授予藍芽權限
- 查看日誌：`adb logcat | grep PrintAgent`

**列印請求失敗**
- 確認 Rust 代理服務正在運行
- 測試健康檢查：`curl http://127.0.0.1:3100/health`
- 檢查藍芽連線狀態

**藍芽無法連接**
- 確認標籤機已配對
- 檢查 MAC 位址是否正確
- 確認標籤機電源開啟且在範圍內

完整故障排除指南請參考 [docs/troubleshooting.md](docs/troubleshooting.md)

## 文件

- [API 文件](docs/api-documentation.md) - HTTP API 使用說明
- [配置指南](docs/configuration.md) - 配置管理詳細說明
- [故障排除](docs/troubleshooting.md) - 常見問題與解決方案
- [測試指南](docs/testing-guide.md) - 測試執行與撰寫指南
- [部署檢查清單](docs/deployment-checklist.md) - 部署前完整檢查清單
- [簽名指南](docs/signing-guide.md) - APK 簽名步驟
- [建置驗證](docs/build-verification.md) - 建置產物驗證

## 開發狀態

專案已完成所有核心功能：

- ✅ 專案結構建立
- ✅ Android Gradle 配置
- ✅ Rust 交叉編譯配置
- ✅ Android 權限管理模組
- ✅ Android WebView 容器
- ✅ Android Foreground Service
- ✅ Rust HTTP Server 基礎
- ✅ 列印請求處理邏輯
- ✅ Rust 藍芽管理模組
- ✅ 藍芽管理器與 HTTP Server 整合
- ✅ 錯誤處理與日誌系統
- ✅ 配置管理系統（支援熱重載）
- ✅ 完整測試套件
- ✅ 建置與打包流程
- ✅ 文件與部署準備

詳細實作計畫請參考 `.kiro/specs/pda-local-print-agent/tasks.md`

## 效能指標

- **列印延遲**: < 500ms（藍芽連線正常時）
- **記憶體使用**: < 50MB（閒置狀態）
- **CPU 使用**: < 5%（閒置狀態）
- **APK 大小**: < 20MB
- **啟動時間**: < 3 秒

## 安全性

- **Localhost Only**: HTTP 服務僅接受來自 127.0.0.1 的請求
- **無認證需求**: 由於僅限 localhost，依賴 Android 沙箱隔離
- **權限最小化**: 僅請求必要的藍芽與前台服務權限
- **無資料儲存**: 不儲存敏感的列印內容
- **ProGuard**: Release 建置啟用程式碼混淆

## 貢獻

本專案為內部專案，僅供 WMS 團隊使用。

### 開發流程

1. 從 `main` 分支建立功能分支
2. 實作功能並撰寫測試
3. 確保所有測試通過
4. 提交 Pull Request
5. 經過 Code Review 後合併

### 程式碼風格

- **Kotlin**: 遵循 [Kotlin Coding Conventions](https://kotlinlang.org/docs/coding-conventions.html)
- **Rust**: 使用 `rustfmt` 格式化，遵循 [Rust Style Guide](https://doc.rust-lang.org/1.0.0/style/)

## 授權

內部專案 - 僅供 WMS 團隊使用

## 聯絡資訊

- **技術支援**: WMS 開發團隊
- **問題回報**: [GitHub Issues] 或內部問題追蹤系統
- **文件問題**: 請提交 Pull Request 或聯絡技術團隊

## 版本歷史

| 版本 | 日期 | 變更內容 |
|------|------|----------|
| 1.0.0 | 2026-02-25 | 初始版本發布 |

---

**注意**: 使用前請詳閱 [部署檢查清單](docs/deployment-checklist.md) 並完成所有必要步驟。
