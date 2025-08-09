mod shared;

use shared::{Book, Message, AddBookRequest, UpdateBookRequest, DeleteBookRequest, QueryRequest, RegisterRequest, LoginRequest, constants, utils};
use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::{Arc, Mutex};
use tokio::net::TcpStream;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use warp::Filter;
use chrono::{DateTime, Utc};
use warp::http::StatusCode;

type RequestHistory = Arc<Mutex<HashMap<String, chrono::DateTime<Utc>>>>;

async fn send_message_to_server(message: Message) -> Result<Message, Box<dyn std::error::Error + Send + Sync>> {
    let mut stream = TcpStream::connect(constants::SERVER_ADDRESS).await?;
    let message_json = serde_json::to_string(&message)?;

    stream.write_all(format!("{}\n", message_json).as_bytes()).await?;

    let mut reader = BufReader::new(stream);
    let mut response = String::new();
    reader.read_line(&mut response).await?;

    let response: Message = serde_json::from_str(&response)?;
    Ok(response)
}

// 從請求頭中提取JWT Token
fn extract_token_from_header(headers: &warp::http::HeaderMap) -> Option<String> {
    headers
        .get("authorization")
        .and_then(|auth_header| auth_header.to_str().ok())
        .and_then(|auth_str| {
            if auth_str.starts_with("Bearer ") {
                Some(auth_str[7..].to_string())
            } else {
                None
            }
        })
}

// 驗證JWT Token並獲取用戶ID
async fn verify_token_and_get_user_id(token: &str) -> Result<String, String> {
    let message = Message::VerifyToken {
        token: token.to_string(),
    };

    match send_message_to_server(message).await {
        Ok(Message::Response { success: true, data, .. }) => {
            if let Some(data) = data {
                if let Some(user) = data.get("user") {
                    if let Some(user_id) = user.get("id") {
                        if let Some(id_str) = user_id.as_str() {
                            return Ok(id_str.to_string());
                        }
                    }
                }
            }
            Err("無效的響應格式".to_string())
        }
        Ok(Message::Response { success: false, message, .. }) => Err(message),
        Err(e) => Err(format!("服務器通訊錯誤: {}", e)),
        _ => Err("未知錯誤".to_string()),
    }
}

async fn register_handler(user: RegisterRequest) -> Result<impl warp::Reply, Infallible> {
    let message = Message::Register {
        username: user.username,
        email: user.email,
        password: user.password,
    };

    match send_message_to_server(message).await {
        Ok(response) => Ok(warp::reply::json(&response)),
        Err(e) => {
            let error_response = serde_json::json!({
                "success": false,
                "message": format!("服務器通訊錯誤: {}", e)
            });
            Ok(warp::reply::json(&error_response))
        }
    }
}

async fn login_handler(credentials: LoginRequest) -> Result<impl warp::Reply, Infallible> {
    let message = Message::Login {
        username: credentials.username,
        password: credentials.password,
    };

    match send_message_to_server(message).await {
        Ok(response) => Ok(warp::reply::json(&response)),
        Err(e) => {
            let error_response = serde_json::json!({
                "success": false,
                "message": format!("服務器通訊錯誤: {}", e)
            });
            Ok(warp::reply::json(&error_response))
        }
    }
}

async fn verify_token_handler(headers: warp::http::HeaderMap) -> Result<impl warp::Reply, Infallible> {
    if let Some(token) = extract_token_from_header(&headers) {
        match verify_token_and_get_user_id(&token).await {
            Ok(user_id) => {
                let response = serde_json::json!({
                    "success": true,
                    "message": "Token 有效",
                    "user_id": user_id
                });
                Ok(warp::reply::json(&response))
            }
            Err(error_msg) => {
                let response = serde_json::json!({
                    "success": false,
                    "message": error_msg
                });
                Ok(warp::reply::json(&response))
            }
        }
    } else {
        let response = serde_json::json!({
            "success": false,
            "message": "缺少認證令牌"
        });
        Ok(warp::reply::json(&response))
    }
}

async fn add_book_handler(
    book: AddBookRequest,
    headers: warp::http::HeaderMap,
    history: RequestHistory,
) -> Result<impl warp::Reply, Infallible> {
    // 驗證JWT Token
    let user_id = match extract_token_from_header(&headers) {
        Some(token) => match verify_token_and_get_user_id(&token).await {
            Ok(user_id) => user_id,
            Err(error_msg) => {
                let response = serde_json::json!({
                    "success": false,
                    "message": error_msg
                });
                return Ok(warp::reply::json(&response));
            }
        },
        None => {
            let response = serde_json::json!({
                "success": false,
                "message": "缺少認證令牌"
            });
            return Ok(warp::reply::json(&response));
        }
    };

    let request_key = utils::generate_request_key(&book.title, &book.author, &book.excerpt);

    if utils::is_duplicate_request(&history, &request_key) {
        let response = serde_json::json!({
            "success": false,
            "message": "請求太頻繁，請稍後再試"
        });
        return Ok(warp::reply::json(&response));
    }

    // 驗證輸入數據
    if let Err(error_msg) = utils::validate_book_data(&book.title, &book.author) {
        let response = serde_json::json!({
            "success": false,
            "message": error_msg
        });
        return Ok(warp::reply::json(&response));
    }

    let message = Message::Add {
        title: book.title,
        author: book.author,
        excerpt: book.excerpt,
        user_id,
    };

    match send_message_to_server(message).await {
        Ok(response) => Ok(warp::reply::json(&response)),
        Err(e) => {
            let error_response = serde_json::json!({
                "success": false,
                "message": format!("服務器通訊錯誤: {}", e)
            });
            Ok(warp::reply::json(&error_response))
        }
    }
}

async fn query_books_handler(
    query: QueryRequest,
    headers: warp::http::HeaderMap,
) -> Result<impl warp::Reply, Infallible> {
    // 驗證JWT Token
    let user_id = match extract_token_from_header(&headers) {
        Some(token) => match verify_token_and_get_user_id(&token).await {
            Ok(user_id) => user_id,
            Err(error_msg) => {
                let response = serde_json::json!({
                    "success": false,
                    "message": error_msg
                });
                return Ok(warp::reply::json(&response));
            }
        },
        None => {
            let response = serde_json::json!({
                "success": false,
                "message": "缺少認證令牌"
            });
            return Ok(warp::reply::json(&response));
        }
    };

    let message = Message::Query { 
        query: query.query,
        user_id,
    };

    match send_message_to_server(message).await {
        Ok(response) => Ok(warp::reply::json(&response)),
        Err(e) => {
            let error_response = serde_json::json!({
                "success": false,
                "message": format!("服務器通訊錯誤: {}", e)
            });
            Ok(warp::reply::json(&error_response))
        }
    }
}

async fn update_book_handler(
    update: UpdateBookRequest,
    headers: warp::http::HeaderMap,
) -> Result<impl warp::Reply, Infallible> {
    // 驗證JWT Token
    let user_id = match extract_token_from_header(&headers) {
        Some(token) => match verify_token_and_get_user_id(&token).await {
            Ok(user_id) => user_id,
            Err(error_msg) => {
                let response = serde_json::json!({
                    "success": false,
                    "message": error_msg
                });
                return Ok(warp::reply::json(&response));
            }
        },
        None => {
            let response = serde_json::json!({
                "success": false,
                "message": "缺少認證令牌"
            });
            return Ok(warp::reply::json(&response));
        }
    };

    let message = Message::Update {
        id: update.id,
        title: update.title,
        author: update.author,
        excerpt: update.excerpt,
        user_id,
    };

    match send_message_to_server(message).await {
        Ok(response) => Ok(warp::reply::json(&response)),
        Err(e) => {
            let error_response = serde_json::json!({
                "success": false,
                "message": format!("服務器通訊錯誤: {}", e)
            });
            Ok(warp::reply::json(&error_response))
        }
    }
}

async fn delete_book_handler(
    delete: DeleteBookRequest,
    headers: warp::http::HeaderMap,
) -> Result<impl warp::Reply, Infallible> {
    // 驗證JWT Token
    let user_id = match extract_token_from_header(&headers) {
        Some(token) => match verify_token_and_get_user_id(&token).await {
            Ok(user_id) => user_id,
            Err(error_msg) => {
                let response = serde_json::json!({
                    "success": false,
                    "message": error_msg
                });
                return Ok(warp::reply::json(&response));
            }
        },
        None => {
            let response = serde_json::json!({
                "success": false,
                "message": "缺少認證令牌"
            });
            return Ok(warp::reply::json(&response));
        }
    };

    let message = Message::Delete { 
        id: delete.id,
        user_id,
    };

    match send_message_to_server(message).await {
        Ok(response) => Ok(warp::reply::json(&response)),
        Err(e) => {
            let error_response = serde_json::json!({
                "success": false,
                "message": format!("服務器通訊錯誤: {}", e)
            });
            Ok(warp::reply::json(&error_response))
        }
    }
}

#[tokio::main]
async fn main() {
    println!("正在啟動書籍管理客戶端 Web 服務器...");

    let request_history: RequestHistory = Arc::new(Mutex::new(HashMap::new()));

    let cors = warp::cors()
        .allow_any_origin()
        .allow_headers(vec!["content-type"])
        .allow_methods(vec!["GET", "POST", "PUT", "DELETE"]);

    // 靜態文件服務
    let static_files = warp::path("static")
        .and(warp::fs::dir("static"));

    // 主頁
    let index = warp::path::end()
        .and(warp::get())
        .and(warp::fs::file("static/index.html"));

    // 用戶認證路由
    let register = warp::path("api")
        .and(warp::path("auth"))
        .and(warp::path("register"))
        .and(warp::post())
        .and(warp::body::json())
        .and_then(register_handler);

    let login = warp::path("api")
        .and(warp::path("auth"))
        .and(warp::path("login"))
        .and(warp::post())
        .and(warp::body::json())
        .and_then(login_handler);

    let verify_token = warp::path("api")
        .and(warp::path("auth"))
        .and(warp::path("verify"))
        .and(warp::get())
        .and(warp::header::headers_cloned())
        .and_then(verify_token_handler);

    // API 路由
    let add_book = warp::path("api")
        .and(warp::path("books"))
        .and(warp::post())
        .and(warp::body::json())
        .and(warp::header::headers_cloned())
        .and(warp::any().map(move || request_history.clone()))
        .and_then(add_book_handler);

    let query_books = warp::path("api")
        .and(warp::path("books"))
        .and(warp::get())
        .and(warp::query::<QueryRequest>())
        .and(warp::header::headers_cloned())
        .and_then(query_books_handler);

    let update_book = warp::path("api")
        .and(warp::path("books"))
        .and(warp::put())
        .and(warp::body::json())
        .and(warp::header::headers_cloned())
        .and_then(update_book_handler);

    let delete_book = warp::path("api")
        .and(warp::path("books"))
        .and(warp::delete())
        .and(warp::body::json())
        .and(warp::header::headers_cloned())
        .and_then(delete_book_handler);

    let routes = static_files
        .or(index)
        .or(register)
        .or(login)
        .or(verify_token)
        .or(add_book)
        .or(query_books)
        .or(update_book)
        .or(delete_book)
        .with(cors);

    println!("Web 客戶端運行在 http://{}.{}.{}.{}:{}",
             constants::CLIENT_ADDRESS.0[0],
             constants::CLIENT_ADDRESS.0[1],
             constants::CLIENT_ADDRESS.0[2],
             constants::CLIENT_ADDRESS.0[3],
             constants::CLIENT_ADDRESS.1);
    println!("請在瀏覽器中打開 http://{}.{}.{}.{}:{} 來使用書籍管理系統",
             constants::CLIENT_ADDRESS.0[0],
             constants::CLIENT_ADDRESS.0[1],
             constants::CLIENT_ADDRESS.0[2],
             constants::CLIENT_ADDRESS.0[3],
             constants::CLIENT_ADDRESS.1);

    warp::serve(routes)
        .run(constants::CLIENT_ADDRESS)
        .await;
}
