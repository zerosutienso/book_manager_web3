use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// 書籍資料結構
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Book {
    pub id: String,
    pub title: String,
    pub author: String,
    pub excerpt: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub user_id: String, // 書籍所屬用戶
}

/// 用戶資料結構
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
    pub last_login: Option<DateTime<Utc>>,
}

/// JWT Claims
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // 用戶ID
    pub username: String,
    pub exp: usize, // 過期時間
    pub iat: usize, // 簽發時間
}

/// 客戶端與服務器之間的訊息協議
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "action")]
pub enum Message {
    /// 用戶註冊請求
    Register {
        username: String,
        email: String,
        password: String,
    },
    /// 用戶登錄請求
    Login {
        username: String,
        password: String,
    },
    /// 驗證 Token 請求
    VerifyToken {
        token: String,
    },
    /// 新增書籍請求
    Add { 
        title: String, 
        author: String, 
        excerpt: String,
        user_id: String,
    },
    /// 查詢書籍請求
    Query { 
        query: Option<String>,
        user_id: String,
    },
    /// 刪除書籍請求
    Delete { 
        id: String,
        user_id: String,
    },
    /// 更新書籍請求
    Update { 
        id: String, 
        title: Option<String>, 
        author: Option<String>, 
        excerpt: Option<String>,
        user_id: String,
    },
    /// 服務器響應
    Response { 
        success: bool, 
        data: Option<serde_json::Value>, 
        message: String 
    },
}

/// Web API 請求結構
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct AddBookRequest {
    pub title: String,
    pub author: String,
    pub excerpt: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateBookRequest {
    pub id: String,
    pub title: Option<String>,
    pub author: Option<String>,
    pub excerpt: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DeleteBookRequest {
    pub id: String,
}

#[derive(Debug, Deserialize)]
pub struct QueryRequest {
    pub query: Option<String>,
}

/// 常數定義
pub mod constants {
    /// TCP 服務器地址
    pub const SERVER_ADDRESS: &str = "127.0.0.1:8080";
    
    /// Web 客戶端地址
    pub const CLIENT_ADDRESS: ([u8; 4], u16) = ([127, 0, 0, 1], 3030);
    
    /// 數據存儲文件名
    pub const STORAGE_FILE: &str = "books.json";
    
    /// 用戶數據存儲文件名
    pub const USERS_FILE: &str = "users.json";
    
    /// JWT 密鑰
    pub const JWT_SECRET: &str = "your-secret-key-change-in-production";
    
    /// JWT 過期時間（小時）
    pub const JWT_EXPIRATION_HOURS: i64 = 24;
    
    /// 重複請求檢查時間間隔（秒）
    pub const DUPLICATE_CHECK_INTERVAL: i64 = 10;
    
    /// 請求歷史清理時間（分鐘）
    pub const REQUEST_HISTORY_CLEANUP_MINUTES: i64 = 5;
}

/// 工具函數
pub mod utils {
    use super::*;
    use std::collections::HashMap;
    use bcrypt::{hash, verify, DEFAULT_COST};
    use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey};
    use chrono::Utc;
    
    /// 生成請求唯一標識符
    pub fn generate_request_key(title: &str, author: &str, excerpt: &str) -> String {
        format!("{}|{}|{}", title, author, excerpt)
    }
    
    /// 檢查是否為重複請求
    pub fn is_duplicate_request(
        history: &std::sync::Arc<std::sync::Mutex<HashMap<String, DateTime<Utc>>>>,
        key: &str,
    ) -> bool {
        let mut hist = history.lock().unwrap();
        let now = Utc::now();
        
        // 清理過期的請求記錄
        hist.retain(|_, timestamp| {
            now.signed_duration_since(*timestamp).num_minutes() < constants::REQUEST_HISTORY_CLEANUP_MINUTES
        });
        
        // 檢查是否在指定時間內有相同請求
        if let Some(last_time) = hist.get(key) {
            if now.signed_duration_since(*last_time).num_seconds() < constants::DUPLICATE_CHECK_INTERVAL {
                return true;
            }
        }
        
        hist.insert(key.to_string(), now);
        false
    }
    
    /// 驗證書籍數據是否有效
    pub fn validate_book_data(title: &str, author: &str) -> Result<(), String> {
        if title.trim().is_empty() {
            return Err("書名不能為空".to_string());
        }
        
        if author.trim().is_empty() {
            return Err("作者不能為空".to_string());
        }
        
        if title.len() > 200 {
            return Err("書名長度不能超過200字符".to_string());
        }
        
        if author.len() > 100 {
            return Err("作者名長度不能超過100字符".to_string());
        }
        
        Ok(())
    }
    
    /// 檢查書籍是否重複
    pub fn is_book_duplicate(books: &HashMap<String, Book>, title: &str, author: &str) -> bool {
        books.values().any(|book| {
            book.title.eq_ignore_ascii_case(title) && book.author.eq_ignore_ascii_case(author)
        })
    }
    
    /// 搜索書籍
    pub fn search_books(books: &HashMap<String, Book>, query: &str) -> Vec<Book> {
        let search_term = query.to_lowercase();
        let mut results: Vec<Book> = books
            .values()
            .filter(|book| {
                book.title.to_lowercase().contains(&search_term)
                    || book.author.to_lowercase().contains(&search_term)
                    || book.excerpt.to_lowercase().contains(&search_term)
            })
            .cloned()
            .collect();
        
        // 按更新時間排序，最新的在前
        results.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        results
    }
    
    /// 格式化日期時間
    pub fn format_datetime(dt: &DateTime<Utc>) -> String {
        dt.format("%Y-%m-%d %H:%M:%S UTC").to_string()
    }
    
    /// 密碼哈希
    pub fn hash_password(password: &str) -> Result<String, String> {
        hash(password, DEFAULT_COST).map_err(|e| format!("密碼哈希失敗: {}", e))
    }
    
    /// 驗證密碼
    pub fn verify_password(password: &str, hash: &str) -> bool {
        verify(password, hash).unwrap_or(false)
    }
    
    /// 生成 JWT Token
    pub fn generate_jwt_token(user_id: &str, username: &str) -> Result<String, String> {
        let now = Utc::now();
        let exp = (now + chrono::Duration::hours(constants::JWT_EXPIRATION_HOURS)).timestamp() as usize;
        let iat = now.timestamp() as usize;
        
        let claims = Claims {
            sub: user_id.to_string(),
            username: username.to_string(),
            exp,
            iat,
        };
        
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(constants::JWT_SECRET.as_ref()),
        )
        .map_err(|e| format!("JWT 生成失敗: {}", e))
    }
    
    /// 驗證 JWT Token
    pub fn verify_jwt_token(token: &str) -> Result<Claims, String> {
        decode::<Claims>(
            token,
            &DecodingKey::from_secret(constants::JWT_SECRET.as_ref()),
            &Validation::default(),
        )
        .map(|data| data.claims)
        .map_err(|e| format!("JWT 驗證失敗: {}", e))
    }
    
    /// 驗證用戶名格式
    pub fn validate_username(username: &str) -> Result<(), String> {
        if username.trim().is_empty() {
            return Err("用戶名不能為空".to_string());
        }
        
        if username.len() < 3 {
            return Err("用戶名長度不能少於3個字符".to_string());
        }
        
        if username.len() > 50 {
            return Err("用戶名長度不能超過50個字符".to_string());
        }
        
        if !username.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
            return Err("用戶名只能包含字母、數字、下劃線和連字符".to_string());
        }
        
        Ok(())
    }
    
    /// 驗證郵箱格式
    pub fn validate_email(email: &str) -> Result<(), String> {
        if email.trim().is_empty() {
            return Err("郵箱不能為空".to_string());
        }
        
        if !email.contains('@') || !email.contains('.') {
            return Err("郵箱格式不正確".to_string());
        }
        
        if email.len() > 100 {
            return Err("郵箱長度不能超過100個字符".to_string());
        }
        
        Ok(())
    }
    
    /// 驗證密碼強度
    pub fn validate_password(password: &str) -> Result<(), String> {
        if password.len() < 6 {
            return Err("密碼長度不能少於6個字符".to_string());
        }
        
        if password.len() > 100 {
            return Err("密碼長度不能超過100個字符".to_string());
        }
        
        Ok(())
    }
    
    /// 檢查用戶名是否重複
    pub fn is_username_taken(users: &HashMap<String, User>, username: &str) -> bool {
        users.values().any(|user| user.username.eq_ignore_ascii_case(username))
    }
    
    /// 檢查郵箱是否重複
    pub fn is_email_taken(users: &HashMap<String, User>, email: &str) -> bool {
        users.values().any(|user| user.email.eq_ignore_ascii_case(email))
    }
}