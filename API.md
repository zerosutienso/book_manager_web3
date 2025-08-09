# 📡 API 文檔

書籍管理系統 REST API 完整文檔

## 🔗 基礎信息

- **基礎 URL**: `http://127.0.0.1:3030`
- **認證方式**: JWT Bearer Token
- **內容類型**: `application/json`
- **字符編碼**: UTF-8

## 🔐 認證系統

### 用戶註冊

註冊新用戶賬戶

**端點**: `POST /api/auth/register`

**請求頭**:
```http
Content-Type: application/json
```

**請求體**:
```json
{
  "username": "string",    // 用戶名 (3-50字符，字母數字下劃線連字符)
  "email": "string",       // 郵箱地址 (有效郵箱格式，最大100字符)
  "password": "string"     // 密碼 (6-100字符)
}
```

**成功響應** (200):
```json
{
  "action": "Response",
  "success": true,
  "data": {
    "user": {
      "id": "uuid",
      "username": "string",
      "email": "string",
      "created_at": "2024-08-08T12:00:00Z"
    },
    "token": "jwt_token_string"
  },
  "message": "用戶 username 註冊成功"
}
```

**錯誤響應** (200):
```json
{
  "action": "Response",
  "success": false,
  "data": null,
  "message": "錯誤描述"
}
```

**可能的錯誤**:
- `用戶名不能為空`
- `用戶名長度不能少於3個字符`
- `用戶名只能包含字母、數字、下劃線和連字符`
- `郵箱格式不正確`
- `密碼長度不能少於6個字符`
- `用戶名已存在`
- `郵箱已被註冊`

---

### 用戶登錄

使用用戶名和密碼登錄

**端點**: `POST /api/auth/login`

**請求頭**:
```http
Content-Type: application/json
```

**請求體**:
```json
{
  "username": "string",    // 用戶名
  "password": "string"     // 密碼
}
```

**成功響應** (200):
```json
{
  "action": "Response",
  "success": true,
  "data": {
    "user": {
      "id": "uuid",
      "username": "string",
      "email": "string",
      "last_login": "2024-08-08T12:00:00Z"
    },
    "token": "jwt_token_string"
  },
  "message": "用戶 username 登錄成功"
}
```

**錯誤響應** (200):
```json
{
  "action": "Response",
  "success": false,
  "data": null,
  "message": "用戶名或密碼錯誤"
}
```

---

### Token 驗證

驗證 JWT Token 的有效性

**端點**: `GET /api/auth/verify`

**請求頭**:
```http
Authorization: Bearer <jwt_token>
```

**成功響應** (200):
```json
{
  "action": "Response",
  "success": true,
  "data": {
    "user": {
      "id": "uuid",
      "username": "string",
      "email": "string",
      "last_login": "2024-08-08T12:00:00Z"
    },
    "valid": true
  },
  "message": "Token 有效"
}
```

**錯誤響應** (200):
```json
{
  "action": "Response",
  "success": false,
  "data": null,
  "message": "JWT 驗證失敗: 錯誤描述"
}
```

## 📚 書籍管理

### 獲取書籍列表

獲取當前用戶的書籍列表，支持搜索

**端點**: `GET /api/books`

**請求頭**:
```http
Authorization: Bearer <jwt_token>
```

**查詢參數**:
- `query` (可選): 搜索關鍵詞，支持書名、作者、書摘搜索

**示例**:
```http
GET /api/books
GET /api/books?query=論語
```

**成功響應** (200):
```json
{
  "action": "Response",
  "success": true,
  "data": [
    {
      "id": "uuid",
      "title": "書名",
      "author": "作者",
      "excerpt": "書摘內容",
      "user_id": "uuid",
      "created_at": "2024-08-08T12:00:00Z",
      "updated_at": "2024-08-08T12:00:00Z"
    }
  ],
  "message": "找到 1 本書"
}
```

**錯誤響應** (200):
```json
{
  "action": "Response",
  "success": false,
  "data": null,
  "message": "缺少認證令牌"
}
```

---

### 添加書籍

添加新書籍到個人書庫

**端點**: `POST /api/books`

**請求頭**:
```http
Authorization: Bearer <jwt_token>
Content-Type: application/json
```

**請求體**:
```json
{
  "title": "string",       // 書名 (必填，最大200字符)
  "author": "string",      // 作者 (必填，最大100字符)
  "excerpt": "string"      // 書摘 (可選)
}
```

**成功響應** (200):
```json
{
  "action": "Response",
  "success": true,
  "data": {
    "id": "uuid",
    "title": "書名",
    "author": "作者",
    "excerpt": "書摘內容",
    "user_id": "uuid",
    "created_at": "2024-08-08T12:00:00Z",
    "updated_at": "2024-08-08T12:00:00Z"
  },
  "message": "成功新增書籍: 書名"
}
```

**錯誤響應** (200):
```json
{
  "action": "Response",
  "success": false,
  "data": null,
  "message": "錯誤描述"
}
```

**可能的錯誤**:
- `書名不能為空`
- `作者不能為空`
- `書名長度不能超過200字符`
- `作者名長度不能超過100字符`
- `您已經添加過這本書！`
- `請求太頻繁，請稍後再試`

---

### 更新書籍

更新現有書籍信息

**端點**: `PUT /api/books`

**請求頭**:
```http
Authorization: Bearer <jwt_token>
Content-Type: application/json
```

**請求體**:
```json
{
  "id": "string",          // 書籍ID (必填)
  "title": "string",       // 新書名 (可選)
  "author": "string",      // 新作者 (可選)
  "excerpt": "string"      // 新書摘 (可選)
}
```

**成功響應** (200):
```json
{
  "action": "Response",
  "success": true,
  "data": {
    "id": "uuid",
    "title": "更新後的書名",
    "author": "更新後的作者",
    "excerpt": "更新後的書摘",
    "user_id": "uuid",
    "created_at": "2024-08-08T12:00:00Z",
    "updated_at": "2024-08-08T12:30:00Z"
  },
  "message": "成功更新書籍"
}
```

**錯誤響應** (200):
```json
{
  "action": "Response",
  "success": false,
  "data": null,
  "message": "錯誤描述"
}
```

**可能的錯誤**:
- `找不到指定的書籍`
- `您沒有權限編輯這本書`
- `書名不能為空`
- `作者不能為空`

---

### 刪除書籍

從個人書庫中刪除書籍

**端點**: `DELETE /api/books`

**請求頭**:
```http
Authorization: Bearer <jwt_token>
Content-Type: application/json
```

**請求體**:
```json
{
  "id": "string"           // 書籍ID (必填)
}
```

**成功響應** (200):
```json
{
  "action": "Response",
  "success": true,
  "data": null,
  "message": "成功刪除書籍: 書名"
}
```

**錯誤響應** (200):
```json
{
  "action": "Response",
  "success": false,
  "data": null,
  "message": "錯誤描述"
}
```

**可能的錯誤**:
- `找不到指定的書籍`
- `您沒有權限刪除這本書`

## 🔒 安全機制

### JWT Token
- **有效期**: 24小時
- **算法**: HS256
- **包含信息**: 用戶ID、用戶名、簽發時間、過期時間

### 權限控制
- 所有書籍操作都需要有效的 JWT Token
- 用戶只能操作自己的書籍
- 跨用戶訪問會被拒絕

### 請求限制
- 添加書籍有頻率限制（10秒內不能重複提交相同內容）
- 輸入數據會進行嚴格驗證

## 📝 使用示例

### JavaScript 示例

```javascript
// 用戶註冊
async function register(username, email, password) {
  const response = await fetch('/api/auth/register', {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({ username, email, password })
  });
  return await response.json();
}

// 用戶登錄
async function login(username, password) {
  const response = await fetch('/api/auth/login', {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({ username, password })
  });
  const result = await response.json();
  if (result.success) {
    localStorage.setItem('authToken', result.data.token);
  }
  return result;
}

// 獲取書籍列表
async function getBooks(query = '') {
  const token = localStorage.getItem('authToken');
  const url = query ? `/api/books?query=${encodeURIComponent(query)}` : '/api/books';
  
  const response = await fetch(url, {
    headers: {
      'Authorization': `Bearer ${token}`
    }
  });
  return await response.json();
}

// 添加書籍
async function addBook(title, author, excerpt) {
  const token = localStorage.getItem('authToken');
  
  const response = await fetch('/api/books', {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      'Authorization': `Bearer ${token}`
    },
    body: JSON.stringify({ title, author, excerpt })
  });
  return await response.json();
}

// 更新書籍
async function updateBook(id, title, author, excerpt) {
  const token = localStorage.getItem('authToken');
  
  const response = await fetch('/api/books', {
    method: 'PUT',
    headers: {
      'Content-Type': 'application/json',
      'Authorization': `Bearer ${token}`
    },
    body: JSON.stringify({ id, title, author, excerpt })
  });
  return await response.json();
}

// 刪除書籍
async function deleteBook(id) {
  const token = localStorage.getItem('authToken');
  
  const response = await fetch('/api/books', {
    method: 'DELETE',
    headers: {
      'Content-Type': 'application/json',
      'Authorization': `Bearer ${token}`
    },
    body: JSON.stringify({ id })
  });
  return await response.json();
}
```

### cURL 示例

```bash
# 用戶註冊
curl -X POST http://127.0.0.1:3030/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{"username":"testuser","email":"test@example.com","password":"password123"}'

# 用戶登錄
curl -X POST http://127.0.0.1:3030/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username":"testuser","password":"password123"}'

# 獲取書籍列表
curl -X GET http://127.0.0.1:3030/api/books \
  -H "Authorization: Bearer YOUR_JWT_TOKEN"

# 添加書籍
curl -X POST http://127.0.0.1:3030/api/books \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer YOUR_JWT_TOKEN" \
  -d '{"title":"論語","author":"孔子","excerpt":"學而時習之，不亦說乎"}'

# 更新書籍
curl -X PUT http://127.0.0.1:3030/api/books \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer YOUR_JWT_TOKEN" \
  -d '{"id":"book_id","title":"新書名","author":"新作者"}'

# 刪除書籍
curl -X DELETE http://127.0.0.1:3030/api/books \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer YOUR_JWT_TOKEN" \
  -d '{"id":"book_id"}'
```

## ❌ 錯誤代碼

所有 API 響應都使用 HTTP 200 狀態碼，實際的成功/失敗狀態通過響應體中的 `success` 字段判斷。

### 常見錯誤信息

| 錯誤信息 | 描述 | 解決方案 |
|---------|------|----------|
| `缺少認證令牌` | 請求頭中沒有 Authorization | 添加 Bearer Token |
| `JWT 驗證失敗` | Token 無效或過期 | 重新登錄獲取新 Token |
| `用戶不存在` | Token 中的用戶ID無效 | 重新註冊或登錄 |
| `您沒有權限操作這本書` | 嘗試操作其他用戶的書籍 | 只操作自己的書籍 |
| `請求太頻繁` | 短時間內重複提交 | 等待10秒後重試 |

## 🔄 版本信息

- **API 版本**: 2.0.0
- **最後更新**: 2024年8月
- **兼容性**: 向後兼容 1.x 版本的書籍操作 API

---

如有疑問或需要技術支持，請查看項目文檔或提交 Issue。