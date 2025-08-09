# 📚 書籍管理系統

一個基於 Rust 開發的現代化多用戶書籍管理系統，具備完整的用戶認證、數據隔離和 Web 界面。

## ✨ 功能特性

### 🔐 用戶認證系統
- **用戶註冊與登錄**：安全的用戶賬戶管理
- **JWT 認證**：基於 Token 的會話管理（24小時有效期）
- **密碼加密**：使用 bcrypt 進行密碼哈希存儲
- **自動認證檢查**：頁面訪問時自動驗證登錄狀態

### 📖 書籍管理功能
- **個人書庫**：每個用戶擁有獨立的書籍收藏
- **CRUD 操作**：完整的增加、查詢、更新、刪除功能
- **智能搜索**：支持書名、作者、書摘的全文搜索
- **實時編輯**：在線編輯書籍信息
- **重複檢測**：防止添加重複書籍

### 🎨 用戶界面
- **響應式設計**：支持桌面和移動設備
- **現代化 UI**：美觀的漸變設計和動畫效果
- **即時反饋**：實時表單驗證和錯誤提示
- **鍵盤快捷鍵**：提升操作效率

### 🛡️ 安全特性
- **數據隔離**：用戶只能訪問自己的書籍
- **輸入驗證**：前後端雙重數據驗證
- **XSS 防護**：HTML 轉義處理
- **請求限制**：防止頻繁提交攻擊

## 🏗️ 系統架構

```
[瀏覽器] ↔ [Web客戶端:3030] ↔ [TCP服務器:8080] ↔ [JSON文件存儲]
```

### 核心組件
- **TCP 服務器** (`src/server.rs`) - 處理業務邏輯和數據存儲
- **Web 客戶端** (`src/client.rs`) - 提供 REST API 和靜態文件服務
- **共享庫** (`src/shared.rs`) - 定義數據結構和通用功能
- **前端界面** (`static/`) - 響應式 Web 界面

## 🔧 技術棧

### 後端技術
- **Rust** - 主要編程語言
- **Tokio** - 異步運行時
- **Serde** - JSON 序列化/反序列化
- **Warp** - Web 框架
- **bcrypt** - 密碼哈希
- **jsonwebtoken** - JWT 認證
- **UUID** - 唯一標識符生成
- **Chrono** - 日期時間處理

### 前端技術
- **原生 HTML/CSS/JavaScript** - 無框架依賴
- **CSS Grid & Flexbox** - 現代布局
- **Web APIs** - Fetch、LocalStorage 等

## 📦 安裝與運行

### 前置要求
- Rust 1.70+ 
- Visual Studio Build Tools (Windows) 或 GCC (Linux/macOS)

### 安裝步驟

1. **克隆項目**
   ```bash
   git clone <repository-url>
   cd book_manager
   ```

2. **編譯項目**
   ```bash
   cargo build --release
   ```

3. **啟動服務器**
   ```bash
   # 啟動 TCP 服務器
   ./target/release/server
   
   # 在另一個終端啟動 Web 客戶端
   ./target/release/client
   ```

4. **訪問系統**
   ```
   打開瀏覽器訪問：http://127.0.0.1:3030
   ```

## 🚀 使用指南

### 首次使用
1. 訪問系統會自動跳轉到登錄頁面
2. 點擊「註冊」標籤創建新賬號
3. 填寫用戶名、郵箱和密碼（密碼至少6位）
4. 註冊成功後自動登錄並跳轉到主頁

### 書籍管理
- **添加書籍**：填寫書名、作者和書摘
- **搜索書籍**：在搜索框輸入關鍵詞
- **編輯書籍**：點擊書籍卡片上的「編輯」按鈕
- **刪除書籍**：點擊「刪除」按鈕並確認

### 快捷鍵
- `Ctrl + F` - 聚焦搜索框
- `Escape` - 取消編輯模式

## 📊 數據結構

### 用戶數據 (users.json)
```json
{
  "user_id": {
    "id": "uuid",
    "username": "用戶名",
    "email": "郵箱地址",
    "password_hash": "bcrypt哈希",
    "created_at": "創建時間",
    "last_login": "最後登錄時間"
  }
}
```

### 書籍數據 (books.json)
```json
{
  "book_id": {
    "id": "uuid",
    "title": "書名",
    "author": "作者",
    "excerpt": "書摘",
    "user_id": "所屬用戶ID",
    "created_at": "創建時間",
    "updated_at": "更新時間"
  }
}
```

## 🔌 API 文檔

### 認證 API

#### 用戶註冊
```http
POST /api/auth/register
Content-Type: application/json

{
  "username": "用戶名",
  "email": "郵箱",
  "password": "密碼"
}
```

#### 用戶登錄
```http
POST /api/auth/login
Content-Type: application/json

{
  "username": "用戶名",
  "password": "密碼"
}
```

#### 驗證 Token
```http
GET /api/auth/verify
Authorization: Bearer <jwt_token>
```

### 書籍 API

#### 獲取書籍列表
```http
GET /api/books?query=搜索關鍵詞
Authorization: Bearer <jwt_token>
```

#### 添加書籍
```http
POST /api/books
Authorization: Bearer <jwt_token>
Content-Type: application/json

{
  "title": "書名",
  "author": "作者",
  "excerpt": "書摘"
}
```

#### 更新書籍
```http
PUT /api/books
Authorization: Bearer <jwt_token>
Content-Type: application/json

{
  "id": "書籍ID",
  "title": "新書名",
  "author": "新作者",
  "excerpt": "新書摘"
}
```

#### 刪除書籍
```http
DELETE /api/books
Authorization: Bearer <jwt_token>
Content-Type: application/json

{
  "id": "書籍ID"
}
```

## ⚙️ 配置說明

### 常數配置 (src/shared.rs)
```rust
pub mod constants {
    pub const SERVER_ADDRESS: &str = "127.0.0.1:8080";
    pub const CLIENT_ADDRESS: ([u8; 4], u16) = ([127, 0, 0, 1], 3030);
    pub const JWT_SECRET: &str = "your-secret-key-change-in-production";
    pub const JWT_EXPIRATION_HOURS: i64 = 24;
    pub const DUPLICATE_CHECK_INTERVAL: i64 = 10;
}
```

### 生產環境配置建議
- 更改 JWT_SECRET 為強隨機字符串
- 使用 HTTPS 協議
- 配置防火牆規則
- 設置日誌記錄
- 使用數據庫替代 JSON 文件存儲

## 🧪 測試

### 功能測試
```bash
# 運行單元測試
cargo test

# 運行集成測試
cargo test --test integration_tests
```

### 手動測試場景
1. **多用戶隔離測試**
   - 註冊多個用戶
   - 驗證數據隔離效果

2. **安全測試**
   - 測試未授權訪問
   - 驗證 Token 過期處理

3. **功能測試**
   - 測試所有 CRUD 操作
   - 驗證搜索功能

## 🔍 故障排除

### 常見問題

**Q: 編譯失敗，提示找不到 link.exe**
A: 需要安裝 Visual Studio Build Tools 或 Visual Studio Community

**Q: 無法訪問 Web 界面**
A: 確保兩個服務都已啟動，檢查端口是否被占用

**Q: 登錄後立即跳轉回登錄頁**
A: 檢查 JWT Token 是否正確生成，確認系統時間正確

**Q: 書籍數據丟失**
A: 檢查 books.json 和 users.json 文件權限

### 日誌查看
服務器會在控制台輸出運行日誌，包括：
- 客戶端連接信息
- 請求處理狀態
- 錯誤信息

## 🚧 開發計劃

### 近期計劃
- [ ] 數據庫集成 (PostgreSQL/SQLite)
- [ ] 批量導入/導出功能
- [ ] 書籍封面上傳
- [ ] 高級搜索篩選

### 長期計劃
- [ ] 移動端 App
- [ ] 社交分享功能
- [ ] 讀書筆記系統
- [ ] 推薦算法

## 🤝 貢獻指南

1. Fork 項目
2. 創建功能分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 開啟 Pull Request

## 📄 許可證

本項目採用 MIT 許可證 - 查看 [LICENSE](LICENSE) 文件了解詳情

## 👥 作者

- **開發者** - 書籍管理系統

## 🙏 致謝

感謝以下開源項目：
- [Rust](https://www.rust-lang.org/) - 系統編程語言
- [Tokio](https://tokio.rs/) - 異步運行時
- [Warp](https://github.com/seanmonstar/warp) - Web 框架
- [Serde](https://serde.rs/) - 序列化框架

---

**版本：** 2.0.0 (用戶認證版本)  
**更新時間：** 2024年8月

如有問題或建議，請提交 Issue 或聯繫開發者。