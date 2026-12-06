# 行魚輸入法 (XingYu IME)

**「行如流水，如魚得水」— 專為 macOS 打造的 Rust × Swift 高效能智慧繁體注音與中英混打輸入法**

<div align="center">

<img src="assets/banner.png" alt="XingYu IME Banner" width="100%" />

<br />
<br />


[![Platform](https://img.shields.io/badge/macOS-13.0%2B-0F172A?logo=apple&logoColor=white)](https://www.apple.com/macos/)
[![Core](https://img.shields.io/badge/Core-Rust-EA580C?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Frontend](https://img.shields.io/badge/Frontend-Swift%20%2F%20IMK-F05138?logo=swift&logoColor=white)](https://swift.org/)
[![Tests](https://img.shields.io/badge/cargo%20test-26%20passed-059669)](#七-開發與測試-development--testing)
[![License: MIT](https://img.shields.io/badge/License-MIT-0284C7)](LICENSE)

*An intelligent, low-latency Traditional Chinese (Bopomofo / Zhuyin) & seamless English mixed-typing Input Method Editor for macOS, powered by a Rust Lattice-Viterbi engine and a native Swift InputMethodKit UI.*

</div>

---

## 效果展示與介面預覽 (Demo & Screenshots)

### 即時組字、重選、注音文直出與中英混打動畫

<p align="center">
  <img src="assets/demo_typing.gif" alt="XingYu IME Typing & Reselection Demo" width="760" />
</p>

### 候選字詞列（橫向／直向 × 自訂／注音／英文標籤）與偏好設定

<p align="center">
  <img src="assets/screenshot_candidates.png" alt="XingYu IME Candidate Bar & Menu Bar Icon" width="840" />
</p>

<p align="center">
  <img src="assets/screenshot_preferences.png" alt="XingYu IME Preferences UI" width="840" />
</p>

---

## 一、 核心特色 (Features)

- **連續整句組字與 Viterbi 智慧斷詞**
  - 內建 **172,592 筆**繁體中文注音詞庫（`rust_engine/data/lexicon.txt`，融合 [McBopomofo](https://github.com/openvanilla/McBopomofo) MIT 開源詞庫與詞頻權重），涵蓋常用單字、二字詞、三字詞與四字成語片語。
  - 透過 **Lattice + Viterbi 動態規劃解碼器**（`Lazy<Arc<PrefixTrie>>` 單例共享載入），支援長句連續不間斷輸入，邊打邊動態修正最佳上下文切詞。
- **句中區段游標、多頁選字與點擊操作**
  - 打完長句後可使用 `←` / `→` 移動至句子中的任一詞彙區段原地更換候選詞，且即使縮短多音節詞（例如將「第一」改選為「地」），仍會自動保留後續音節繼續編輯。
  - 透過數字鍵、滑鼠點擊或選字空白鍵選取最後一字後，會自動收合候選視窗並保持底線組字狀態（可隨時按 `←` / `→` / `↓` 再次重選或繼續輸入）；按 `Return (Enter)` 則直接確認並送出整句（無需多按一次 Enter）。
  - 支援**台灣注音文直出 (`[注]`)**：單一注音符號（如 `ㄅ`、`ㄏ`、`ㄓ`、`ㄧ`、`ㄚ`）保底出現在第 1 頁候選列，完整音節（如 `ㄓㄨˋ`、`ㄏㄠˇ`）亦可直接選取純注音符號表達語意。
  - 支援**候選詞分頁瀏覽**（每頁 `5~9` 字可調，最多 200 筆同音字詞）：透過 `↑` / `↓` / `Tab`、`PageUp` / `PageDown`（`Fn + ↑/↓`）、選字模式 `[` / `]` 或滑鼠點擊 `‹` / `›` 自由翻頁，突破單頁 9 字限制。
  - 支援偏好設定中的**水平橫向 / 垂直直向**候選視窗切換，並精準跟隨當前編輯區段游標位置顯示。
- **順序容錯拼合與長句錯字隔離 (Out-of-Order & Typo Isolation)**
  - 高速打字時若不小心將單一音節內的聲母、介音或韻母順序微微打顛倒，引擎會自動進行音韻合法性正規化容錯，減少卡字重打的挫折。
  - 輸入長句時若後段不慎打錯注音或誤觸按鍵，僅該錯字區段會保持原按鍵，不會讓前面已組出的中文字句整段退回英文。
- **無縫中英混打、單按 Shift 純英文與全／半形切換**
  - **單按 Shift 即時切換 (`[中]` ↔ `[A]`)**：選單列自動顯示專屬的 `[中]`／`[A]` 狀態圖示（切回其他輸入法時自動隱藏）；切換至純英文模式 (`[A]`) 時無任何緩衝區或選字窗，保有最原始的基本英文輸入。
  - **Shift + Space 全形／半形切換**：中文模式下 `Shift + 1~0` 預設輸出半形特殊符號（`!@#$%^&*()`），按下 `Shift + Space` 可隨時切換全形（`[中全]`／`[A全]`）與半形狀態。
  - **英文連續輸入**：可直接連續輸入多個英文單字並透過空白鍵分隔，不必反覆切換輸入法或被多餘的 Enter 打斷。
  - **Shift + 英文直接輸出大寫**：中英混打模式下按住 `Shift + 英文字母` 時直接輸出純大寫英文，不觸發選字；若正組中文則先確認先前中文後再直接輸出大寫字母。
  - **英文行內灰色預選補字 (`Tab`)**：輸入前幾個英文字母（純英文或混打句尾）時，游標後方會出現灰色預選英文補字，按下 `Tab` 即可一鍵補全該單字。
  - **標點符號留置暫存區**：組字期間輸入標點（如 `，。？！「」` 或半形 `!()`）不會強制送出清空緩衝區，可隨時用方向鍵回到標點前方修改文字或選字，並可用 `↑` 快速互換全／半形。
  - **一聲自動成字**：位於未標調中文音節尾端時，空白鍵自動作為「一聲（陰平）」完成音節並繼續輸入下一字。
- **SQLite WAL 自適應學習與自訂辭典熱重載**
  - 本地 `SQLite`（WAL 模式）持續記錄個人用詞頻率（Unigram）與詞彙二元搭配（Bigram），越打越貼近個人習慣。
  - 支援純文字自訂辭典（`custom_dict.txt`），修改存檔後自動 **Hot-Reload 熱重載**，自訂詞條無條件強制置頂於第一候選。
- **macOS 原生毛玻璃 UI 與選單列適配**
  - 採用 `SwiftUI` + `AppKit`（InputMethodKit）打造跟隨游標的毛玻璃懸浮候選視窗與原生 Template 選單列飛魚圖示，並內建四分頁「偏好設定」介面（`Command + ,`）。

---

## 二、 系統架構 (Architecture)

```mermaid
graph TB
    User["使用者按鍵事件 (macOS App / NSEvent)"] --> IMK["InputController.swift (IMKInputController)"]
    IMK -->|全形標點 / 快捷鍵 / 狀態控制| UI["CandidateWindow.swift (SwiftUI 毛玻璃浮窗)"]
    IMK -->|C-ABI FFI JSON Snapshot| Bridge["EngineBridge.swift"]
    Bridge --> Rust["Rust 核心引擎 (libxingyu_engine.a)"]

    subgraph "Rust Core Engine (rust_engine/)"
        Rust --> Layout["大千注音映射與鍵位抽象 (KeyboardLayout)"]
        Layout --> Phonetics["注音拼合與順序容錯 (phonetics/zhuyin.rs)"]
        Phonetics --> Decoder["Viterbi 整句解碼與區段游標 (engine/decoder.rs)"]
        Decoder <--> Trie["內建詞庫 172,592 詞條 (lexicon.txt)"]
        Decoder <--> Custom["自訂辭典熱重載 (custom_dict.txt)"]
        Decoder <--> SQLite["個人學習庫 WAL (user_learning.db)"]
    end
```

---

## 三、 快速安裝與啟用 (Installation)

### 方式一：透過 Homebrew 安裝（推薦，免自行編譯）

支援 macOS 13.0 (Ventura) 以上之 Apple Silicon 與 Intel Mac：

```bash
brew install --cask ADT109119/tap/xingyu-ime
```

> [!NOTE]
> 若使用 Homebrew 7.x 以上版本首次安裝第三方 Tap 時出現 untrusted tap 提示，請先執行 `brew trust ADT109119/tap` 再安裝。

升級版本：

```bash
brew upgrade --cask xingyu-ime
```

### 方式二：從 GitHub Releases 下載預編譯檔

1. 前往 [Releases 頁面](https://github.com/ADT109119/XingYu-IME/releases) 下載最新的 `XingYuIME-*-universal.zip` 並解壓縮得到 `XingYuIME.app`。
2. 因專案採用 Ad-hoc 簽章，請在終端機複製至輸入法目錄並清除隔離標記：

```bash
mkdir -p "$HOME/Library/Input Methods"
killall XingYuIME 2>/dev/null || true
rm -rf "$HOME/Library/Input Methods/XingYuIME.app"
cp -R ~/Downloads/XingYuIME.app "$HOME/Library/Input Methods/XingYuIME.app"
xattr -cr "$HOME/Library/Input Methods/XingYuIME.app"
killall TextInputMenuAgent TextInputSwitcher 2>/dev/null || true
```

### 方式三：從原始碼一鍵編譯與安裝

#### 系統需求

- **macOS 13.0 (Ventura)** 或更新版本
- **Rust Toolchain** (`rustc`、`cargo`)
- **Xcode Command Line Tools** (`swiftc`、`codesign`)
- **Python 3**（供安裝腳本寫入 `com.apple.HIToolbox.plist` 啟用紀錄）

```bash
git clone https://github.com/ADT109119/XingYu-IME.git
cd XingYu-IME

# 編譯 Rust 靜態庫與 Swift .app，並自動安裝至 ~/Library/Input Methods/
chmod +x scripts/build.sh scripts/install.sh
./scripts/install.sh
```

> [!TIP]
> 若系統設定選單尚未立即出現新輸入法，請於安裝後執行以下步驟：
> 1. 打開 **系統設定 (System Settings)** → **鍵盤 (Keyboard)** → **文字輸入「編輯」**。
> 2. 點擊左下角 `+`，於 **繁體中文** 清單中選擇 **「行魚輸入法」** 並加入。
> 3. 若系統剛完成首次 `TISRegisterInputSource` 註冊，建議重新登入 macOS 或重新啟動一次該應用程式。

---

## 四、 操作說明與快捷鍵 (Shortcuts)

### 輸入與選詞控制

| 按鍵 | 功能說明 |
| :--- | :--- |
| **大千式注音按鍵** | 連續輸入注音符號（如 `s`=ㄋ、`u`=ㄧ、`3`=ˇ），支援音節內順序微調容錯 |
| **英文字母** | 支援中英混合輸入與行內灰色英文預選補字（可按 `Tab` 直接補全） |
| **單按 Shift** | 切換 **中英混打模式 (`中`)** 與 **純英文輸入模式 (`A`)**（選單列專屬狀態圖示即時切換顯示 `中` / `A`；純英文模式完全無緩衝區與選字窗，維持原生英文直接輸入） |
| **Shift + Space** | 切換此輸入法的 **半形（預設）／全形** 模式（選單列狀態圖示同步顯示 `中全` / `A全`，切換 `Shift + 數字鍵` 特殊符號、空白與英數字元之全／半形） |
| **Shift + 英文字母** | 中英混打模式下按住 `Shift + 英文字母` 直接輸出純英文大寫（不觸發選字）；若正組中文則先確認中文再直接輸出 |
| **Space (空白鍵)** | 於未標調中文音節尾端作為「一聲（陰平）」；選字模式下套用目前高亮候選詞；一般組字狀態下送出緩衝並支援英文空白接續 |
| **← / → 方向鍵** | 於暫存區已轉換的中文字／音節間移動游標（可搭配 `Backspace` / `Fn+Backspace` 刪字或句中插入）；水平選單模式下左右切換項目 |
| **↑ 方向鍵** | 開啟華碩式快速轉換選單，於游標位置切換 **純注音文 `[注]`、英文原文／單字 `[英]`/`[全英]`、異調 `[調]`、常見近音 `[近音]` 或拆併詞** |
| **↓ 方向鍵** | 專門進入一般候選選字／選詞選單（含同音字詞、自訂詞與英文補全） |
| **Tab** | 若游標後方出現行內半透明英文補字，立即補入完整單字；否則開啟／循環切換候選清單 |
| **PageUp / PageDown (`Fn + ↑/↓`)** | 快速切換上／下一頁候選詞（選字模式下亦可按 `[` / `]` 或點擊 `‹` / `›` 翻頁） |
| **數字鍵 1 ~ 9** | 選字／轉換選單狀態下按主鍵盤 `1~9` 或數字小鍵盤 `1~9` 套用當前頁對應編號候選詞 |
| **Return (Enter)** | 確認並送出整句組字結果（含數字鍵盤 Enter；選完最後一字直接送出並關閉選字窗，不會多跳一次；若於句中先選較短前段詞，會推進至剩餘音節繼續編輯） |
| **Backspace** | 針對已轉換的中文字直接刪除整個字元（不再退回逐鍵英文刪字）；尚未成字的音節按鍵或英文單字則逐鍵刪除；緩衝區為空時放行給系統刪除 |
| **Escape** | 退出選字／游標重選模式，或清空尚未送出的組字緩衝區 |
| **Command + ,** | 隨時開啟「行魚輸入法偏好設定」視窗 |

### 標點與特殊符號快捷鍵

| 按鍵組合 | 輸出符號 | 按鍵組合 | 輸出符號 |
| :--- | :---: | :--- | :---: |
| `Shift + ,` / `Ctrl + ,` | `，` | `Shift + .` / `Ctrl + .` | `。` |
| `Shift + /` / `Ctrl + /` | `？` | `Shift + ;` / `Ctrl + ;` | `：` |
| `Ctrl + 1` / `Ctrl + 6` | `！` / `……` | `Ctrl + '` / `\` / `` ` `` | `、` |
| `[` / `]` | `「` / `」` | `Shift + [` / `Shift + ]` | `『` / `』` |
| `'` / `Shift + '` | `’` / `”` | `Shift + \` / `Shift + ` `` | `｜` / `～` |
| `Shift + -` | `——` | `=` / `Shift + =` | `＝` / `＋` |
| `Shift + 1~0`（半形預設） | `!` `@` `#` `$` `%` `^` `&` `*` `(` `)` | `Shift + 1~0`（`Shift+Space` 全形） | `！` `＠` `＃` `＄` `％` `＾` `＆` `＊` `（` `）` |

---

## 五、 自訂辭典與個人資料路徑

行魚輸入法將個人化設定與學習資料保存於：

- **自訂辭典**：`~/Library/Application Support/XingYuIME/custom_dict.txt`
- **學習資料庫**：`~/Library/Application Support/XingYuIME/user_learning.db`

自訂辭典格式為 Tab 或空白分隔（第三欄權重為選填）：

```text
# 格式：詞條 [Tab] 注音或英文字串 [Tab] 權重(選填)
行魚輸入法	ㄒㄧㄥˊ ㄩˊ ㄕㄨ ㄖㄨˋ ㄈㄚˇ	5000
人工智慧	ㄖㄣˊ ㄍㄨㄥ ㄓˋ ㄏㄨㄟˋ	3000
XingYuIME	XingYuIME	5000
```

您也可以直接透過 `Command + ,` 開啟偏好設定視窗，在「**自訂辭典**」分頁中一鍵新增詞條、開啟編輯或觸發即時重載，並在「**詞袋學習**」分頁查看目前的 Unigram / Bigram 記憶統計與進行重設。

---

## 六、 專案目錄結構 (Project Structure)

```text
IME/
├── assets/                     # Logo (logo.png)、Banner、示範動畫 (demo_typing.gif) 與截圖
├── rust_engine/                # Rust 核心推論引擎 (staticlib + C-ABI)
│   ├── Cargo.toml
│   ├── data/lexicon.txt        # 172,592 筆繁體注音基礎詞庫
│   └── src/
│       ├── lib.rs              # 核心 Engine 狀態機與單元測試
│       ├── engine/             # Viterbi 解碼器 (decoder.rs) 與 SQLite 學習庫 (user_db.rs)
│       ├── ffi/                # Swift C-ABI 橋接層 (c_api.rs)
│       ├── keyboard/           # KeyboardLayout trait 與大千/倚天/拼音鍵盤配置
│       ├── lexicon/            # Trie 前綴詞庫檢索與 CustomDictionary 熱重載
│       └── phonetics/          # 注音音韻拼合與順序容錯
├── swift_frontend/             # macOS Swift + IMK 原生前端
│   ├── Resources/              # Info.plist、AppIcon.icns、XingYuTemplate.tiff (選單列 Template 圖示) 與 *.lproj
│   └── Sources/                # InputController、CandidateWindow、SettingsView 等
├── scripts/
│   ├── build.sh                # 建置 Release 版並打包簽章 build/XingYuIME.app（支援 --universal）
│   ├── install.sh              # 安裝至 ~/Library/Input Methods 並註冊 TIS 輸入來源
│   └── package.sh              # 打包 Universal Binary .zip 與 SHA-256 校驗檔
├── packaging/
│   └── homebrew/Casks/xingyu-ime.rb  # Homebrew Tap Cask 範本
├── .github/workflows/
│   └── release.yml             # 推送 v* tag 自動建置並發布 GitHub Release
├── CONTRIBUTING.md             # 開發與貢獻指南
├── LICENSE                     # MIT License
└── .gitignore
```

---

## 七、 開發與測試 (Development & Testing)

詳細架構導覽與貢獻流程請參閱 [CONTRIBUTING.md](CONTRIBUTING.md)。

```bash
# 執行 Rust 核心引擎單元測試（26 項整合與演算法測試）
cargo test --manifest-path rust_engine/Cargo.toml

# 僅編譯並打包 .app 至 ./build/XingYuIME.app
./scripts/build.sh
```

---

## 八、 授權協議與致謝 (License & Acknowledgments)

- 本專案採用 [MIT License](LICENSE) 授權條款。
- 內建繁體中文注音詞庫包含來自 [openvanilla/McBopomofo](https://github.com/openvanilla/McBopomofo)（MIT License）的字音與詞頻資料，並參考整合來自 [fxsjy/jieba](https://github.com/fxsjy/jieba) 與 [ldkrsi/jieba-zh_TW](https://github.com/ldkrsi/jieba-zh_TW)（MIT License，Copyright (c) 2013 Sun Junyi）的繁體中文詞庫與詞頻資料；內建英文補全詞庫參考整合來自 [en-wl/wordlist](https://github.com/en-wl/wordlist)（SCOWL / ESDB，Copyright 2000-2026 by Kevin Atkinson）的分級詞表；完整第三方授權條款請見 [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md)。
