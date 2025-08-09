mod shared;

use shared::{Book, User, Message, constants, utils};
use std::collections::HashMap;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use chrono::Utc;
use uuid::Uuid;

type BookStorage = Arc<Mutex<HashMap<String, Book>>>;
type UserStorage = Arc<Mutex<HashMap<String, User>>>;

fn load_books() -> HashMap<String, Book> {
    match fs::read_to_string(constants::STORAGE_FILE) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => HashMap::new(),
    }
}

fn save_books(books: &HashMap<String, Book>) {
    if let Ok(json) = serde_json::to_string_pretty(books) {
        let _ = fs::write(constants::STORAGE_FILE, json);
    }
}

fn load_users() -> HashMap<String, User> {
    match fs::read_to_string(constants::USERS_FILE) {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => HashMap::new(),
    }
}

fn save_users(users: &HashMap<String, User>) {
    if let Ok(json) = serde_json::to_string_pretty(users) {
        let _ = fs::write(constants::USERS_FILE, json);
    }
}

fn handle_client(mut stream: TcpStream, book_storage: BookStorage, user_storage: UserStorage) {
    let peer_addr = stream.peer_addr().unwrap_or_else(|_| "unknown".parse().unwrap());
    println!("新客戶端連接: {}", peer_addr);

    let reader = BufReader::new(stream.try_clone().unwrap());
    
    for line in reader.lines() {
        match line {
            Ok(message) => {
                if message.trim().is_empty() {
                    continue;
                }

                let response = match serde_json::from_str::<Message>(&message) {
                    Ok(msg) => handle_message(msg, &book_storage, &user_storage),
                    Err(e) => Message::Response {
                        success: false,
                        data: None,
                        message: format!("JSON 解析錯誤: {}", e),
                    },
                };

                if let Ok(response_json) = serde_json::to_string(&response) {
                    if let Err(e) = writeln!(stream, "{}", response_json) {
                        println!("發送響應失敗 {}: {}", peer_addr, e);
                        break;
                    }
                } else {
                    println!("序列化響應失敗");
                }
            }
            Err(e) => {
                println!("讀取客戶端消息失敗 {}: {}", peer_addr, e);
                break;
            }
        }
    }

    println!("客戶端斷開連接: {}", peer_addr);
}

fn handle_message(message: Message, book_storage: &BookStorage, user_storage: &UserStorage) -> Message {
    match message {
        Message::Register { username, email, password } => {
            // 驗證輸入數據
            if let Err(error_msg) = utils::validate_username(&username) {
                return Message::Response {
                    success: false,
                    data: None,
                    message: error_msg,
                };
            }
            
            if let Err(error_msg) = utils::validate_email(&email) {
                return Message::Response {
                    success: false,
                    data: None,
                    message: error_msg,
                };
            }
            
            if let Err(error_msg) = utils::validate_password(&password) {
                return Message::Response {
                    success: false,
                    data: None,
                    message: error_msg,
                };
            }

            let mut users = user_storage.lock().unwrap();
            
            // 檢查用戶名是否已存在
            if utils::is_username_taken(&users, &username) {
                return Message::Response {
                    success: false,
                    data: None,
                    message: "用戶名已存在".to_string(),
                };
            }
            
            // 檢查郵箱是否已存在
            if utils::is_email_taken(&users, &email) {
                return Message::Response {
                    success: false,
                    data: None,
                    message: "郵箱已被註冊".to_string(),
                };
            }

            // 哈希密碼
            let password_hash = match utils::hash_password(&password) {
                Ok(hash) => hash,
                Err(error_msg) => {
                    return Message::Response {
                        success: false,
                        data: None,
                        message: error_msg,
                    };
                }
            };

            let user = User {
                id: Uuid::new_v4().to_string(),
                username: username.clone(),
                email: email.clone(),
                password_hash,
                created_at: Utc::now(),
                last_login: None,
            };

            let user_id = user.id.clone();
            users.insert(user_id.clone(), user.clone());
            save_users(&users);

            // 生成 JWT Token
            let token = match utils::generate_jwt_token(&user_id, &username) {
                Ok(token) => token,
                Err(error_msg) => {
                    return Message::Response {
                        success: false,
                        data: None,
                        message: error_msg,
                    };
                }
            };

            let response_data = serde_json::json!({
                "user": {
                    "id": user.id,
                    "username": user.username,
                    "email": user.email,
                    "created_at": user.created_at
                },
                "token": token
            });

            Message::Response {
                success: true,
                data: Some(response_data),
                message: format!("用戶 {} 註冊成功", username),
            }
        }
        
        Message::Login { username, password } => {
            let mut users = user_storage.lock().unwrap();
            
            // 查找用戶
            let user_option = users.values_mut().find(|u| u.username.eq_ignore_ascii_case(&username));
            
            match user_option {
                Some(user) => {
                    // 驗證密碼
                    if utils::verify_password(&password, &user.password_hash) {
                        // 更新最後登錄時間
                        user.last_login = Some(Utc::now());
                        
                        // 克隆需要的數據以避免借用衝突
                        let user_id = user.id.clone();
                        let user_username = user.username.clone();
                        let user_email = user.email.clone();
                        let user_last_login = user.last_login;
                        
                        // 保存用戶數據
                        save_users(&users);
                        
                        // 生成 JWT Token
                        let token = match utils::generate_jwt_token(&user_id, &user_username) {
                            Ok(token) => token,
                            Err(error_msg) => {
                                return Message::Response {
                                    success: false,
                                    data: None,
                                    message: error_msg,
                                };
                            }
                        };

                        let response_data = serde_json::json!({
                            "user": {
                                "id": user_id,
                                "username": user_username,
                                "email": user_email,
                                "last_login": user_last_login
                            },
                            "token": token
                        });

                        Message::Response {
                            success: true,
                            data: Some(response_data),
                            message: format!("用戶 {} 登錄成功", username),
                        }
                    } else {
                        Message::Response {
                            success: false,
                            data: None,
                            message: "用戶名或密碼錯誤".to_string(),
                        }
                    }
                }
                None => {
                    Message::Response {
                        success: false,
                        data: None,
                        message: "用戶名或密碼錯誤".to_string(),
                    }
                }
            }
        }
        
        Message::VerifyToken { token } => {
            match utils::verify_jwt_token(&token) {
                Ok(claims) => {
                    let users = user_storage.lock().unwrap();
                    if let Some(user) = users.get(&claims.sub) {
                        let response_data = serde_json::json!({
                            "user": {
                                "id": user.id,
                                "username": user.username,
                                "email": user.email,
                                "last_login": user.last_login
                            },
                            "valid": true
                        });

                        Message::Response {
                            success: true,
                            data: Some(response_data),
                            message: "Token 有效".to_string(),
                        }
                    } else {
                        Message::Response {
                            success: false,
                            data: None,
                            message: "用戶不存在".to_string(),
                        }
                    }
                }
                Err(error_msg) => {
                    Message::Response {
                        success: false,
                        data: None,
                        message: error_msg,
                    }
                }
            }
        }
        
        Message::Add { title, author, excerpt, user_id } => {
            // 驗證用戶是否存在
            {
                let users = user_storage.lock().unwrap();
                if !users.contains_key(&user_id) {
                    return Message::Response {
                        success: false,
                        data: None,
                        message: "用戶不存在".to_string(),
                    };
                }
            }

            // 驗證輸入數據
            if let Err(error_msg) = utils::validate_book_data(&title, &author) {
                return Message::Response {
                    success: false,
                    data: None,
                    message: error_msg,
                };
            }

            let mut books = book_storage.lock().unwrap();
            
            // 檢查用戶是否已有相同書籍
            let user_books: Vec<&Book> = books.values().filter(|b| b.user_id == user_id).collect();
            if user_books.iter().any(|book| book.title.eq_ignore_ascii_case(&title) && book.author.eq_ignore_ascii_case(&author)) {
                return Message::Response {
                    success: false,
                    data: None,
                    message: "您已經添加過這本書！".to_string(),
                };
            }

            let book = Book {
                id: Uuid::new_v4().to_string(),
                title: title.clone(),
                author: author.clone(),
                excerpt: excerpt.clone(),
                created_at: Utc::now(),
                updated_at: Utc::now(),
                user_id: user_id.clone(),
            };

            let book_id = book.id.clone();
            books.insert(book_id.clone(), book.clone());
            save_books(&books);

            Message::Response {
                success: true,
                data: Some(serde_json::to_value(&book).unwrap()),
                message: format!("成功新增書籍: {}", title),
            }
        }
        
        Message::Query { query, user_id } => {
            // 驗證用戶是否存在
            {
                let users = user_storage.lock().unwrap();
                if !users.contains_key(&user_id) {
                    return Message::Response {
                        success: false,
                        data: None,
                        message: "用戶不存在".to_string(),
                    };
                }
            }

            let books = book_storage.lock().unwrap();
            
            // 只返回該用戶的書籍
            let user_books: Vec<Book> = books.values()
                .filter(|book| book.user_id == user_id)
                .cloned()
                .collect();
            
            let results = if let Some(search_term) = query {
                let search_term = search_term.to_lowercase();
                let mut filtered: Vec<Book> = user_books
                    .into_iter()
                    .filter(|book| {
                        book.title.to_lowercase().contains(&search_term)
                            || book.author.to_lowercase().contains(&search_term)
                            || book.excerpt.to_lowercase().contains(&search_term)
                    })
                    .collect();
                filtered.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
                filtered
            } else {
                let mut all_books = user_books;
                all_books.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
                all_books
            };
            
            Message::Response {
                success: true,
                data: Some(serde_json::to_value(&results).unwrap()),
                message: format!("找到 {} 本書", results.len()),
            }
        }
        
        Message::Delete { id, user_id } => {
            // 驗證用戶是否存在
            {
                let users = user_storage.lock().unwrap();
                if !users.contains_key(&user_id) {
                    return Message::Response {
                        success: false,
                        data: None,
                        message: "用戶不存在".to_string(),
                    };
                }
            }

            let mut books = book_storage.lock().unwrap();
            
            // 檢查書籍是否存在且屬於該用戶
            if let Some(book) = books.get(&id) {
                if book.user_id != user_id {
                    return Message::Response {
                        success: false,
                        data: None,
                        message: "您沒有權限刪除這本書".to_string(),
                    };
                }
                
                let book_title = book.title.clone();
                books.remove(&id);
                save_books(&books);
                
                Message::Response {
                    success: true,
                    data: None,
                    message: format!("成功刪除書籍: {}", book_title),
                }
            } else {
                Message::Response {
                    success: false,
                    data: None,
                    message: "找不到指定的書籍".to_string(),
                }
            }
        }
        
        Message::Update { id, title, author, excerpt, user_id } => {
            // 驗證用戶是否存在
            {
                let users = user_storage.lock().unwrap();
                if !users.contains_key(&user_id) {
                    return Message::Response {
                        success: false,
                        data: None,
                        message: "用戶不存在".to_string(),
                    };
                }
            }

            let mut books = book_storage.lock().unwrap();
            
            if let Some(book) = books.get_mut(&id) {
                // 檢查書籍是否屬於該用戶
                if book.user_id != user_id {
                    return Message::Response {
                        success: false,
                        data: None,
                        message: "您沒有權限編輯這本書".to_string(),
                    };
                }

                // 驗證更新數據
                let new_title = title.as_deref().unwrap_or(&book.title);
                let new_author = author.as_deref().unwrap_or(&book.author);
                
                if let Err(error_msg) = utils::validate_book_data(new_title, new_author) {
                    return Message::Response {
                        success: false,
                        data: None,
                        message: error_msg,
                    };
                }

                if let Some(new_title) = title {
                    book.title = new_title;
                }
                if let Some(new_author) = author {
                    book.author = new_author;
                }
                if let Some(new_excerpt) = excerpt {
                    book.excerpt = new_excerpt;
                }
                book.updated_at = Utc::now();
                
                // 克隆更新後的書籍數據
                let updated_book = book.clone();
                
                save_books(&books);
                
                Message::Response {
                    success: true,
                    data: Some(serde_json::to_value(&updated_book).unwrap()),
                    message: "成功更新書籍".to_string(),
                }
            } else {
                Message::Response {
                    success: false,
                    data: None,
                    message: "找不到指定的書籍".to_string(),
                }
            }
        }
        
        _ => Message::Response {
            success: false,
            data: None,
            message: "不支援的操作".to_string(),
        },
    }
}

fn main() -> io::Result<()> {
    println!("正在啟動書籍管理服務器...");
    
    let book_storage = Arc::new(Mutex::new(load_books()));
    let user_storage = Arc::new(Mutex::new(load_users()));
    let listener = TcpListener::bind(constants::SERVER_ADDRESS)?;
    
    println!("服務器運行在 {}", constants::SERVER_ADDRESS);
    println!("等待客戶端連接...");
    
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let book_storage_clone = Arc::clone(&book_storage);
                let user_storage_clone = Arc::clone(&user_storage);
                thread::spawn(move || {
                    handle_client(stream, book_storage_clone, user_storage_clone);
                });
            }
            Err(e) => {
                println!("連接失敗: {}", e);
            }
        }
    }
    
    Ok(())
}