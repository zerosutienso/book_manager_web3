# 👨‍💻 開發者指南

書籍管理系統開發環境設置和貢獻指南

## 🏗️ 項目結構

```
book_manager/
├── src/
│   ├── shared.rs           # 共享數據結構和工具函數
│   ├── server.rs           # TCP 服務器實現
│   └── client.rs           # Web 客戶端實現
├── static/
│   ├── index.html          # 主應用界面
│   └── login.html          # 登錄/註冊界面
├── target/                 # 編譯輸出目錄
├── Cargo.toml             # 項目配置和依賴
├── Cargo.lock             # 依賴版本鎖定
├── README.md              # 項目說明
├── API.md                 # API 文檔
├── DEPLOYMENT.md          # 部署指南
├── DEVELOPMENT.md         # 開發指南（本文件）
├── books.json             # 書籍數據（運行時生成）
└── users.json             # 用戶數據（運行時生成）
```

## 🔧 開發環境設置

### 前置要求

1. **Rust 工具鏈**
   ```bash
   # 安裝 Rust
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source ~/.cargo/env
   
   # 驗證安裝
   rustc --version
   cargo --version
   ```

2. **IDE 推薦**
   - **VS Code** + Rust Analyzer 擴展
   - **IntelliJ IDEA** + Rust 插件
   - **Vim/Neovim** + rust.vim

3. **開發工具**
   ```bash
   # 安裝有用的 Cargo 工具
   cargo install cargo-watch    # 文件變化時自動重新編譯
   cargo install cargo-edit     # 命令行管理依賴
   cargo install cargo-audit    # 安全漏洞檢查
   cargo install cargo-outdated # 檢查過期依賴
   ```

### 克隆和設置

```bash
# 克隆項目
git clone <repository-url>
cd book_manager

# 檢查依賴
cargo check

# 運行測試
cargo test

# 編譯項目
cargo build
```

## 🚀 開發工作流

### 日常開發

1. **啟動開發服務器**
   ```bash
   # 終端 1：啟動 TCP 服務器（自動重載）
   cargo watch -x 'run --bin server'
   
   # 終端 2：啟動 Web 客戶端（自動重載）
   cargo watch -x 'run --bin client'
   ```

2. **代碼格式化**
   ```bash
   # 格式化代碼
   cargo fmt
   
   # 檢查代碼風格
   cargo clippy
   ```

3. **運行測試**
   ```bash
   # 運行所有測試
   cargo test
   
   # 運行特定測試
   cargo test test_name
   
   # 顯示測試輸出
   cargo test -- --nocapture
   ```

### Git 工作流

```bash
# 創建功能分支
git checkout -b feature/new-feature

# 提交更改
git add .
git commit -m "feat: add new feature"

# 推送分支
git push origin feature/new-feature

# 創建 Pull Request
```

## 📁 代碼架構

### 核心模塊

#### 1. shared.rs - 共享模塊
```rust
// 主要組件：
- Book          // 書籍數據結構
- User          // 用戶數據結構  
- Message       // 客戶端-服務器通信協議
- Claims        // JWT 載荷結構
- constants     // 系統常數
- utils         // 工具函數
```

#### 2. server.rs - TCP 服務器
```rust
// 主要功能：
- handle_client()     // 處理客戶端連接
- handle_message()    // 處理消息路由
- load_books()        // 加載書籍數據
- save_books()        // 保存書籍數據
- load_users()        // 加載用戶數據
- save_users()        // 保存用戶數據
```

#### 3. client.rs - Web 客戶端
```rust
// 主要功能：
- register_handler()      // 用戶註冊處理
- login_handler()         // 用戶登錄處理
- verify_token_handler()  // Token 驗證處理
- add_book_handler()      // 添加書籍處理
- query_books_handler()   // 查詢書籍處理
- update_book_handler()   // 更新書籍處理
- delete_book_handler()   // 刪除書籍處理
```

### 數據流

```
[前端] → [HTTP請求] → [Web客戶端] → [TCP消息] → [TCP服務器] → [JSON文件]
```

1. 前端發送 HTTP 請求到 Web 客戶端
2. Web 客戶端驗證 JWT Token
3. Web 客戶端將請求轉換為 TCP 消息
4. TCP 服務器處理消息並操作數據
5. 響應沿相反路徑返回

## 🧪 測試策略

### 單元測試

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_username() {
        assert!(utils::validate_username("validuser").is_ok());
        assert!(utils::validate_username("ab").is_err()); // 太短
        assert!(utils::validate_username("").is_err());   // 空字符串
    }

    #[test]
    fn test_password_hashing() {
        let password = "testpassword";
        let hash = utils::hash_password(password).unwrap();
        assert!(utils::verify_password(password, &hash));
        assert!(!utils::verify_password("wrongpassword", &hash));
    }
}
```

### 集成測試

創建 `tests/integration_test.rs`:
```rust
use std::process::{Command, Stdio};
use std::time::Duration;
use tokio::time::sleep;

#[tokio::test]
async fn test_full_workflow() {
    // 啟動服務器
    let mut server = Command::new("cargo")
        .args(&["run", "--bin", "server"])
        .stdout(Stdio::null())
        .spawn()
        .expect("Failed to start server");

    // 等待服務器啟動
    sleep(Duration::from_secs(2)).await;

    // 啟動客戶端
    let mut client = Command::new("cargo")
        .args(&["run", "--bin", "client"])
        .stdout(Stdio::null())
        .spawn()
        .expect("Failed to start client");

    // 等待客戶端啟動
    sleep(Duration::from_secs(2)).await;

    // 測試 API
    let response = reqwest::get("http://127.0.0.1:3030/static/login.html")
        .await
        .expect("Failed to get response");
    
    assert!(response.status().is_success());

    // 清理
    server.kill().expect("Failed to kill server");
    client.kill().expect("Failed to kill client");
}
```

### 性能測試

```bash
# 使用 wrk 進行負載測試
wrk -t12 -c400 -d30s http://127.0.0.1:3030/

# 使用 ab 進行簡單測試
ab -n 1000 -c 10 http://127.0.0.1:3030/static/login.html
```

## 🔍 調試技巧

### 1. 日誌調試

```rust
// 在代碼中添加調試日誌
println!("Debug: Processing message: {:?}", message);
eprintln!("Error: Failed to process request: {}", error);

// 使用 log crate
use log::{info, warn, error, debug};

info!("Server started on {}", constants::SERVER_ADDRESS);
debug!("Processing book: {}", book.title);
error!("Failed to save data: {}", e);
```

### 2. 使用 Rust 調試器

```bash
# 使用 rust-gdb
rust-gdb target/debug/server

# 使用 lldb (macOS)
rust-lldb target/debug/server
```

### 3. 內存和性能分析

```bash
# 使用 valgrind (Linux)
valgrind --tool=memcheck target/debug/server

# 使用 perf (Linux)
perf record target/release/server
perf report
```

## 📦 依賴管理

### 添加新依賴

```bash
# 添加運行時依賴
cargo add serde_yaml

# 添加開發依賴
cargo add --dev mockall

# 添加特定版本
cargo add tokio@1.0 --features full
```

### 更新依賴

```bash
# 檢查過期依賴
cargo outdated

# 更新依賴
cargo update

# 安全審計
cargo audit
```

### 依賴分析

```bash
# 查看依賴樹
cargo tree

# 分析編譯時間
cargo build --timings
```

## 🎨 代碼風格

### Rust 代碼規範

1. **命名規範**
   ```rust
   // 函數和變量：snake_case
   fn handle_user_request() {}
   let user_name = "test";

   // 類型和特徵：PascalCase
   struct BookManager {}
   trait UserAuthentication {}

   // 常數：SCREAMING_SNAKE_CASE
   const MAX_BOOK_COUNT: usize = 1000;
   ```

2. **錯誤處理**
   ```rust
   // 使用 Result 類型
   fn validate_input(input: &str) -> Result<(), String> {
       if input.is_empty() {
           return Err("Input cannot be empty".to_string());
       }
       Ok(())
   }

   // 使用 ? 操作符
   fn process_request() -> Result<Response, Error> {
       let data = load_data()?;
       let result = process_data(data)?;
       Ok(result)
   }
   ```

3. **文檔注釋**
   ```rust
   /// 驗證用戶輸入的書籍數據
   /// 
   /// # Arguments
   /// 
   /// * `title` - 書籍標題
   /// * `author` - 書籍作者
   /// 
   /// # Returns
   /// 
   /// 如果驗證成功返回 `Ok(())`，否則返回包含錯誤信息的 `Err`
   /// 
   /// # Examples
   /// 
   /// ```
   /// assert!(validate_book_data("論語", "孔子").is_ok());
   /// assert!(validate_book_data("", "").is_err());
   /// ```
   pub fn validate_book_data(title: &str, author: &str) -> Result<(), String> {
       // 實現...
   }
   ```

### 前端代碼規範

1. **JavaScript 風格**
   ```javascript
   // 使用 const/let，避免 var
   const API_BASE_URL = '/api';
   let currentUser = null;

   // 使用箭頭函數
   const handleLogin = async (credentials) => {
       // 實現...
   };

   // 使用模板字符串
   const message = `歡迎，${user.username}！`;
   ```

2. **CSS 組織**
   ```css
   /* 使用 BEM 命名法 */
   .book-card {}
   .book-card__title {}
   .book-card__author {}
   .book-card--featured {}

   /* 使用 CSS 自定義屬性 */
   :root {
       --primary-color: #4CAF50;
       --secondary-color: #2196F3;
   }
   ```

## 🔧 開發工具配置

### VS Code 配置

創建 `.vscode/settings.json`:
```json
{
    "rust-analyzer.checkOnSave.command": "clippy",
    "rust-analyzer.cargo.features": "all",
    "editor.formatOnSave": true,
    "editor.codeActionsOnSave": {
        "source.fixAll": true
    }
}
```

創建 `.vscode/launch.json`:
```json
{
    "version": "0.2.0",
    "configurations": [
        {
            "type": "lldb",
            "request": "launch",
            "name": "Debug Server",
            "cargo": {
                "args": ["build", "--bin=server"],
                "filter": {
                    "name": "server",
                    "kind": "bin"
                }
            }
        }
    ]
}
```

### Git 配置

創建 `.gitignore`:
```gitignore
# Rust
/target/
Cargo.lock

# IDE
.vscode/
.idea/

# 數據文件
books.json
users.json

# 日誌文件
*.log

# 系統文件
.DS_Store
Thumbs.db
```

創建 `.gitattributes`:
```gitattributes
* text=auto
*.rs text
*.toml text
*.md text
*.html text
*.css text
*.js text
```

## 🚀 性能優化

### 編譯優化

在 `Cargo.toml` 中配置：
```toml
[profile.release]
lto = true              # 鏈接時優化
codegen-units = 1       # 減少代碼生成單元
panic = "abort"         # 減少二進制大小
strip = true           # 移除調試符號
opt-level = 3          # 最高優化級別

[profile.dev]
opt-level = 1          # 開發時適度優化
```

### 運行時優化

```rust
// 使用 HashMap 預分配容量
let mut books = HashMap::with_capacity(1000);

// 避免不必要的克隆
fn process_book(book: &Book) -> String {
    // 使用引用而不是克隆
    format!("{} by {}", book.title, book.author)
}

// 使用 Cow 避免不必要的分配
use std::borrow::Cow;

fn get_display_name(name: Option<&str>) -> Cow<str> {
    name.map(Cow::Borrowed).unwrap_or(Cow::Borrowed("Unknown"))
}
```

## 🐛 常見問題解決

### 編譯錯誤

1. **借用檢查器錯誤**
   ```rust
   // 錯誤：同時存在可變和不可變借用
   let mut data = vec![1, 2, 3];
   let first = &data[0];  // 不可變借用
   data.push(4);          // 可變借用 - 錯誤！

   // 解決：縮短借用生命週期
   let mut data = vec![1, 2, 3];
   {
       let first = &data[0];
       println!("{}", first);
   }  // 不可變借用結束
   data.push(4);  // 現在可以可變借用
   ```

2. **生命週期錯誤**
   ```rust
   // 錯誤：返回值的生命週期不明確
   fn get_first(data: &Vec<String>) -> &str {
       &data[0]  // 錯誤：生命週期不匹配
   }

   // 解決：明確指定生命週期
   fn get_first<'a>(data: &'a Vec<String>) -> &'a str {
       &data[0]
   }
   ```

### 運行時錯誤

1. **JSON 解析錯誤**
   ```rust
   // 使用更好的錯誤處理
   match serde_json::from_str::<Message>(&json_str) {
       Ok(message) => handle_message(message),
       Err(e) => {
           eprintln!("JSON 解析失敗: {}", e);
           eprintln!("原始數據: {}", json_str);
           // 返回錯誤響應
       }
   }
   ```

2. **網絡連接錯誤**
   ```rust
   // 添加重試機制
   async fn connect_with_retry(addr: &str, max_retries: u32) -> Result<TcpStream, Error> {
       for attempt in 1..=max_retries {
           match TcpStream::connect(addr).await {
               Ok(stream) => return Ok(stream),
               Err(e) if attempt < max_retries => {
                   eprintln!("連接失敗 (嘗試 {}/{}): {}", attempt, max_retries, e);
                   tokio::time::sleep(Duration::from_secs(1)).await;
               }
               Err(e) => return Err(e),
           }
       }
       unreachable!()
   }
   ```

## 📚 學習資源

### Rust 學習
- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rustlings](https://github.com/rust-lang/rustlings)

### 異步編程
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial)
- [Async Book](https://rust-lang.github.io/async-book/)

### Web 開發
- [Warp Documentation](https://docs.rs/warp/)
- [Serde Guide](https://serde.rs/)

## 🤝 貢獻指南

### 提交 Pull Request

1. **Fork 項目**
2. **創建功能分支**
   ```bash
   git checkout -b feature/amazing-feature
   ```

3. **編寫代碼和測試**
4. **運行檢查**
   ```bash
   cargo fmt
   cargo clippy
   cargo test
   ```

5. **提交更改**
   ```bash
   git commit -m "feat: add amazing feature"
   ```

6. **推送分支**
   ```bash
   git push origin feature/amazing-feature
   ```

7. **創建 Pull Request**

### 提交信息規範

使用 [Conventional Commits](https://www.conventionalcommits.org/) 格式：

```
<type>[optional scope]: <description>

[optional body]

[optional footer(s)]
```

類型：
- `feat`: 新功能
- `fix`: 錯誤修復
- `docs`: 文檔更新
- `style`: 代碼格式化
- `refactor`: 重構
- `test`: 測試相關
- `chore`: 構建過程或輔助工具的變動

示例：
```
feat(auth): add JWT token refresh mechanism

Implement automatic token refresh when tokens are about to expire.
This improves user experience by reducing login interruptions.

Closes #123
```

---

歡迎貢獻代碼！如有問題，請提交 Issue 或聯繫維護者。