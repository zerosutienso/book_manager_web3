# 🚀 部署指南

書籍管理系統生產環境部署完整指南

## 📋 部署概覽

### 系統要求
- **操作系統**: Windows 10+, Linux (Ubuntu 18.04+), macOS 10.15+
- **內存**: 最低 512MB，推薦 1GB+
- **存儲**: 最低 100MB 可用空間
- **網絡**: 需要開放端口 3030 (Web) 和 8080 (TCP)

### 架構組件
```
[負載均衡器] → [Web客戶端:3030] → [TCP服務器:8080] → [數據存儲]
```

## 🔧 開發環境部署

### 前置要求安裝

#### Windows
```powershell
# 安裝 Rust
Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile "rustup-init.exe"
.\rustup-init.exe

# 安裝 Visual Studio Build Tools
Invoke-WebRequest -Uri "https://aka.ms/vs/17/release/vs_buildtools.exe" -OutFile "vs_buildtools.exe"
.\vs_buildtools.exe --quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended
```

#### Linux (Ubuntu/Debian)
```bash
# 更新系統
sudo apt update && sudo apt upgrade -y

# 安裝必要工具
sudo apt install -y curl build-essential pkg-config libssl-dev

# 安裝 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

#### macOS
```bash
# 安裝 Xcode Command Line Tools
xcode-select --install

# 安裝 Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

### 編譯和運行

```bash
# 克隆項目
git clone <repository-url>
cd book_manager

# 編譯發布版本
cargo build --release

# 啟動服務
./target/release/server &    # 後台運行服務器
./target/release/client &    # 後台運行客戶端

# 驗證服務
curl http://127.0.0.1:3030/static/login.html
```

## 🏭 生產環境部署

### 1. 系統準備

#### 創建專用用戶
```bash
# Linux
sudo useradd -r -s /bin/false bookmanager
sudo mkdir -p /opt/bookmanager
sudo chown bookmanager:bookmanager /opt/bookmanager
```

#### 防火牆配置
```bash
# Ubuntu/Debian (UFW)
sudo ufw allow 3030/tcp
sudo ufw allow 8080/tcp

# CentOS/RHEL (firewalld)
sudo firewall-cmd --permanent --add-port=3030/tcp
sudo firewall-cmd --permanent --add-port=8080/tcp
sudo firewall-cmd --reload
```

### 2. 應用部署

#### 編譯優化版本
```bash
# 設置優化環境變量
export RUSTFLAGS="-C target-cpu=native"

# 編譯
cargo build --release

# 複製到部署目錄
sudo cp target/release/server /opt/bookmanager/
sudo cp target/release/client /opt/bookmanager/
sudo cp -r static /opt/bookmanager/
sudo chown -R bookmanager:bookmanager /opt/bookmanager
```

### 3. 配置管理

#### 環境配置文件
創建 `/opt/bookmanager/config.env`:
```bash
# 服務器配置
SERVER_ADDRESS=127.0.0.1:8080
CLIENT_ADDRESS=0.0.0.0:3030

# JWT 配置 (生產環境必須更改)
JWT_SECRET=your-super-secret-jwt-key-change-this-in-production
JWT_EXPIRATION_HOURS=24

# 數據文件路徑
BOOKS_FILE=/opt/bookmanager/data/books.json
USERS_FILE=/opt/bookmanager/data/users.json

# 日誌配置
LOG_LEVEL=info
LOG_FILE=/var/log/bookmanager/app.log
```

#### 創建數據目錄
```bash
sudo mkdir -p /opt/bookmanager/data
sudo mkdir -p /var/log/bookmanager
sudo chown bookmanager:bookmanager /opt/bookmanager/data
sudo chown bookmanager:bookmanager /var/log/bookmanager
```

### 4. 系統服務配置

#### systemd 服務文件

創建 `/etc/systemd/system/bookmanager-server.service`:
```ini
[Unit]
Description=Book Manager TCP Server
After=network.target
Wants=network.target

[Service]
Type=simple
User=bookmanager
Group=bookmanager
WorkingDirectory=/opt/bookmanager
ExecStart=/opt/bookmanager/server
Restart=always
RestartSec=5
StandardOutput=journal
StandardError=journal
SyslogIdentifier=bookmanager-server

# 安全設置
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/opt/bookmanager/data /var/log/bookmanager

[Install]
WantedBy=multi-user.target
```

創建 `/etc/systemd/system/bookmanager-client.service`:
```ini
[Unit]
Description=Book Manager Web Client
After=network.target bookmanager-server.service
Wants=network.target
Requires=bookmanager-server.service

[Service]
Type=simple
User=bookmanager
Group=bookmanager
WorkingDirectory=/opt/bookmanager
ExecStart=/opt/bookmanager/client
Restart=always
RestartSec=5
StandardOutput=journal
StandardError=journal
SyslogIdentifier=bookmanager-client

# 安全設置
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/opt/bookmanager/data /var/log/bookmanager

[Install]
WantedBy=multi-user.target
```

#### 啟用和啟動服務
```bash
# 重新載入 systemd
sudo systemctl daemon-reload

# 啟用服務（開機自啟）
sudo systemctl enable bookmanager-server
sudo systemctl enable bookmanager-client

# 啟動服務
sudo systemctl start bookmanager-server
sudo systemctl start bookmanager-client

# 檢查狀態
sudo systemctl status bookmanager-server
sudo systemctl status bookmanager-client
```

## 🔒 安全配置

### 1. HTTPS 配置 (使用 Nginx)

#### 安裝 Nginx
```bash
# Ubuntu/Debian
sudo apt install nginx

# CentOS/RHEL
sudo yum install nginx
```

#### Nginx 配置
創建 `/etc/nginx/sites-available/bookmanager`:
```nginx
server {
    listen 80;
    server_name your-domain.com;
    return 301 https://$server_name$request_uri;
}

server {
    listen 443 ssl http2;
    server_name your-domain.com;

    # SSL 證書配置
    ssl_certificate /path/to/your/certificate.crt;
    ssl_certificate_key /path/to/your/private.key;
    ssl_protocols TLSv1.2 TLSv1.3;
    ssl_ciphers ECDHE-RSA-AES256-GCM-SHA512:DHE-RSA-AES256-GCM-SHA512:ECDHE-RSA-AES256-GCM-SHA384:DHE-RSA-AES256-GCM-SHA384;
    ssl_prefer_server_ciphers off;

    # 安全頭
    add_header X-Frame-Options DENY;
    add_header X-Content-Type-Options nosniff;
    add_header X-XSS-Protection "1; mode=block";
    add_header Strict-Transport-Security "max-age=63072000; includeSubDomains; preload";

    # 代理到應用
    location / {
        proxy_pass http://127.0.0.1:3030;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }

    # 靜態文件緩存
    location /static/ {
        proxy_pass http://127.0.0.1:3030;
        expires 1y;
        add_header Cache-Control "public, immutable";
    }
}
```

#### 啟用配置
```bash
sudo ln -s /etc/nginx/sites-available/bookmanager /etc/nginx/sites-enabled/
sudo nginx -t
sudo systemctl reload nginx
```

### 2. 防火牆配置

```bash
# 只允許 Nginx 訪問應用端口
sudo ufw deny 3030
sudo ufw deny 8080
sudo ufw allow 'Nginx Full'
sudo ufw enable
```

### 3. 應用安全配置

#### 更新 JWT 密鑰
```bash
# 生成強隨機密鑰
openssl rand -base64 64

# 更新配置文件中的 JWT_SECRET
```

#### 文件權限設置
```bash
sudo chmod 600 /opt/bookmanager/data/*.json
sudo chmod 755 /opt/bookmanager/server
sudo chmod 755 /opt/bookmanager/client
sudo chmod -R 644 /opt/bookmanager/static
```

## 📊 監控和日誌

### 1. 日誌管理

#### 配置 logrotate
創建 `/etc/logrotate.d/bookmanager`:
```
/var/log/bookmanager/*.log {
    daily
    missingok
    rotate 30
    compress
    delaycompress
    notifempty
    create 644 bookmanager bookmanager
    postrotate
        systemctl reload bookmanager-server bookmanager-client
    endscript
}
```

#### 查看日誌
```bash
# 實時查看日誌
sudo journalctl -u bookmanager-server -f
sudo journalctl -u bookmanager-client -f

# 查看錯誤日誌
sudo journalctl -u bookmanager-server --priority=err
```

### 2. 健康檢查

#### 創建健康檢查腳本
創建 `/opt/bookmanager/health-check.sh`:
```bash
#!/bin/bash

# 檢查服務狀態
if ! systemctl is-active --quiet bookmanager-server; then
    echo "ERROR: Server service is not running"
    exit 1
fi

if ! systemctl is-active --quiet bookmanager-client; then
    echo "ERROR: Client service is not running"
    exit 1
fi

# 檢查端口
if ! nc -z localhost 8080; then
    echo "ERROR: TCP server port 8080 is not accessible"
    exit 1
fi

if ! nc -z localhost 3030; then
    echo "ERROR: Web client port 3030 is not accessible"
    exit 1
fi

# 檢查 API 響應
if ! curl -f -s http://localhost:3030/static/login.html > /dev/null; then
    echo "ERROR: Web interface is not responding"
    exit 1
fi

echo "OK: All services are healthy"
exit 0
```

#### 設置定時檢查
```bash
sudo chmod +x /opt/bookmanager/health-check.sh

# 添加到 crontab
echo "*/5 * * * * /opt/bookmanager/health-check.sh >> /var/log/bookmanager/health.log 2>&1" | sudo crontab -u bookmanager -
```

## 🔄 備份和恢復

### 1. 數據備份

#### 創建備份腳本
創建 `/opt/bookmanager/backup.sh`:
```bash
#!/bin/bash

BACKUP_DIR="/opt/bookmanager/backups"
DATE=$(date +%Y%m%d_%H%M%S)
BACKUP_FILE="bookmanager_backup_$DATE.tar.gz"

mkdir -p $BACKUP_DIR

# 創建備份
tar -czf "$BACKUP_DIR/$BACKUP_FILE" \
    -C /opt/bookmanager/data \
    books.json users.json

# 保留最近 30 天的備份
find $BACKUP_DIR -name "bookmanager_backup_*.tar.gz" -mtime +30 -delete

echo "Backup created: $BACKUP_FILE"
```

#### 設置自動備份
```bash
sudo chmod +x /opt/bookmanager/backup.sh

# 每天凌晨 2 點備份
echo "0 2 * * * /opt/bookmanager/backup.sh >> /var/log/bookmanager/backup.log 2>&1" | sudo crontab -u bookmanager -
```

### 2. 數據恢復

```bash
# 停止服務
sudo systemctl stop bookmanager-client bookmanager-server

# 恢復數據
cd /opt/bookmanager/data
sudo tar -xzf /opt/bookmanager/backups/bookmanager_backup_YYYYMMDD_HHMMSS.tar.gz

# 設置權限
sudo chown bookmanager:bookmanager *.json
sudo chmod 600 *.json

# 重啟服務
sudo systemctl start bookmanager-server bookmanager-client
```

## 🔧 性能優化

### 1. 系統優化

#### 調整文件描述符限制
在 `/etc/security/limits.conf` 添加:
```
bookmanager soft nofile 65536
bookmanager hard nofile 65536
```

#### 調整內核參數
在 `/etc/sysctl.conf` 添加:
```
net.core.somaxconn = 65536
net.ipv4.tcp_max_syn_backlog = 65536
```

### 2. 應用優化

#### 編譯優化
```bash
# 使用 PGO (Profile-Guided Optimization)
export RUSTFLAGS="-C target-cpu=native -C opt-level=3"
cargo build --release
```

## 🚨 故障排除

### 常見問題

#### 服務無法啟動
```bash
# 檢查日誌
sudo journalctl -u bookmanager-server --no-pager
sudo journalctl -u bookmanager-client --no-pager

# 檢查端口占用
sudo netstat -tlnp | grep :8080
sudo netstat -tlnp | grep :3030

# 檢查文件權限
ls -la /opt/bookmanager/
```

#### 無法訪問 Web 界面
```bash
# 檢查 Nginx 狀態
sudo systemctl status nginx
sudo nginx -t

# 檢查防火牆
sudo ufw status
```

#### 數據丟失
```bash
# 檢查數據文件
ls -la /opt/bookmanager/data/

# 恢復最近備份
sudo systemctl stop bookmanager-client bookmanager-server
# ... 恢復步驟 ...
sudo systemctl start bookmanager-server bookmanager-client
```

## 📈 擴展部署

### 負載均衡配置

對於高流量場景，可以部署多個實例：

```nginx
upstream bookmanager_backend {
    server 127.0.0.1:3030;
    server 127.0.0.1:3031;
    server 127.0.0.1:3032;
}

server {
    listen 443 ssl http2;
    server_name your-domain.com;
    
    location / {
        proxy_pass http://bookmanager_backend;
        # ... 其他配置 ...
    }
}
```

### 數據庫遷移

對於大規模部署，建議遷移到數據庫：

1. 安裝 PostgreSQL
2. 修改應用代碼使用數據庫
3. 遷移現有 JSON 數據

---

**部署完成後，請務必：**
1. 更改默認的 JWT 密鑰
2. 設置 HTTPS
3. 配置防火牆
4. 設置監控和備份
5. 進行安全測試

如有部署問題，請查看日誌文件或提交 Issue。