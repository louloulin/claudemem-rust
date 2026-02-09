# ClaudeMem 配置指南

本指南详细说明 ClaudeMem 的各种配置选项，包括守护进程配置、CLI 环境变量、MCP 服务器配置等。

## 目录

- [配置文件位置和格式](#配置文件位置和格式)
- [守护进程配置](#守护进程配置)
- [CLI 环境变量](#cli-环境变量)
- [MCP 服务器配置](#mcp-服务器配置)
- [高级配置示例](#高级配置示例)
- [配置最佳实践](#配置最佳实践)
- [故障排查](#故障排查)

---

## 配置文件位置和格式

### 支持的格式

ClaudeMem 守护进程支持两种配置文件格式：

- **YAML** (`.yml`, `.yaml`) - 更易读，推荐用于手动编辑
- **TOML** (`.toml`) - 更简洁，适合程序化生成

### 配置文件查找顺序

守护进程会按以下优先级查找配置文件（从高到低）：

1. 当前目录：`./claudemem.yml`
2. 当前目录：`./claudemem.yaml`
3. 当前目录：`./claudemem.toml`
4. 用户配置目录：`~/.config/claudemem/daemon.yml`
5. 用户配置目录：`~/.config/claudemem/daemon.yaml`
6. 用户配置目录：`~/.config/claudemem/daemon.toml`
7. 系统配置目录：`/etc/claudemem/daemon.yml`
8. 系统配置目录：`/etc/claudemem/daemon.yaml`
9. 系统配置目录：`/etc/claudemem/daemon.toml`

**说明**：找到第一个有效配置文件后停止查找，后续文件会被忽略。

### 推荐位置

| 使用场景 | 推荐位置 | 说明 |
|---------|---------|------|
| **开发环境** | `./claudemem.yml` | 项目根目录，版本控制 |
| **个人使用** | `~/.config/claudemem/daemon.yml` | 用户级配置，不污染项目 |
| **系统部署** | `/etc/claudemem/daemon.yml` | 全局配置，多用户共享 |

---

## 守护进程配置

### 完整配置示例

```yaml
# claudemem.yml (YAML格式)

daemon:
  # 优雅关闭超时(秒)
  shutdown_timeout_secs: 30

  # 健康检查间隔(秒)
  health_check_interval_secs: 10

  # PID文件路径
  pid_file: "/tmp/claudemem-daemon.pid"

  # 工作目录(可选)
  work_dir: "/var/lib/claudemem"

logging:
  # 日志目录
  dir: "/var/log/claudemem"

  # 日志文件前缀
  prefix: "claudemem"

  # 日志级别: trace, debug, info, warn, error
  level: "info"

  # 日志轮转策略
  rotation: "daily"  # daily, hourly, size, none

  # 按大小轮转时的最大文件大小(MB)
  # max_size_mb: 100  # 仅在rotation="size"时使用

api:
  # 监听地址
  host: "127.0.0.1"

  # 监听端口
  port: 3777

  # 存储文件路径
  store_path: "/var/lib/claudemem/store.cmem"
```

### 配置项详解

#### daemon 守护进程配置

| 配置项 | 类型 | 默认值 | 说明 |
|-------|------|-------|------|
| `shutdown_timeout_secs` | `u64` | `30` | 优雅关闭超时时间（秒） |
| `health_check_interval_secs` | `u64` | `10` | 健康检查间隔时间（秒） |
| `pid_file` | `string` | `/tmp/claudemem-daemon.pid` | PID文件路径 |
| `work_dir` | `string` | `None` | 工作目录（可选） |

**shutdown_timeout_secs**：收到关闭信号后，等待现有请求完成的超时时间。超时后强制关闭。

**health_check_interval_secs**：定期检查存储文件健康状态的间隔时间。

**pid_file**：守护进程启动时写入 PID 的文件路径，用于防止重复启动。

**work_dir**：守护进程的工作目录，如果未指定则使用当前目录。

#### logging 日志配置

| 配置项 | 类型 | 默认值 | 说明 |
|-------|------|-------|------|
| `dir` | `string` | `/tmp/claudemem-logs` | 日志文件目录 |
| `prefix` | `string` | `claudemem` | 日志文件名前缀 |
| `level` | `string` | `info` | 日志级别 |
| `rotation` | `enum` | `daily` | 日志轮转策略 |

**日志级别**：

- `trace` - 最详细，跟踪所有执行细节
- `debug` - 调试信息，开发时使用
- `info` - 一般信息（默认，生产推荐）
- `warn` - 警告信息
- `error` - 仅错误信息

**日志轮转策略**：

| 策略 | 说明 | 示例文件名 |
|------|------|-----------|
| `daily` | 每天午夜创建新日志 | `claudemem-2026-02-09.log` |
| `hourly` | 每小时创建新日志 | `claudemem-2026-02-09-14.log` |
| `size` | 达到指定大小时轮转 | `claudemem.log`, `claudemem.1.log` |
| `none` | 不轮转，单个日志文件 | `claudemem.log` |

#### api API 服务器配置

| 配置项 | 类型 | 默认值 | 说明 |
|-------|------|-------|------|
| `host` | `string` | `127.0.0.1` | 监听地址 |
| `port` | `u16` | `3777` | 监听端口 |
| `store_path` | `string` | **必需** | 存储文件路径 |

**host**：默认监听本地回环地址。如需远程访问，可设为 `0.0.0.0`，但需注意安全风险。

**port**：默认 3777。Claude Code MCP 集成通常使用 37778。

**store_path**：指定 `.cmem` 存储文件的完整路径。

---

## CLI 环境变量

CLI 工具（`claudemem`）支持以下环境变量：

### 存储相关

| 环境变量 | 说明 | 默认值 | 示例 |
|---------|------|-------|------|
| `CLAUDEMEM_STORE` | 存储文件路径 | `./store.cmem` | `export CLAUDEMEM_STORE=/data/mem.cmem` |
| `CLAUDEMEM_WAL_SIZE` | WAL 预分配大小 | `16MB` | `export CLAUDEMEM_WAL_SIZE=32MB` |

### 日志相关

| 环境变量 | 说明 | 默认值 | 示例 |
|---------|------|-------|------|
| `CLAUDEMEM_LOG` | 日志级别 | `info` | `export CLAUDEMEM_LOG=debug` |
| `RUST_LOG` | Rust 日志级别（更细粒度） | `info` | `export RUST_LOG=claudemem_core=debug` |

### API 相关

| 环境变量 | 说明 | 默认值 | 示例 |
|---------|------|-------|------|
| `CLAUDEMEM_HOST` | API 服务器地址 | `127.0.0.1` | `export CLAUDEMEM_HOST=0.0.0.0` |
| `CLAUDEMEM_PORT` | API 服务器端口 | `3777` | `export CLAUDEMEM_PORT=8080` |

### 使用示例

```bash
# 设置存储文件路径
export CLAUDEMEM_STORE=~/my-memories.cmem

# 启用调试日志
export CLAUDEMEM_LOG=debug

# 指定 API 端口
export CLAUDEMEM_PORT=37778

# 运行 CLI
claudemem query "搜索内容"
```

---

## MCP 服务器配置

### Claude Desktop MCP 配置

Claude Desktop 通过 `claude_desktop_config.json` 文件配置 MCP 服务器。

#### 配置文件位置

| 平台 | 配置文件路径 |
|------|-------------|
| **macOS** | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| **Windows** | `%APPDATA%\Claude\claude_desktop_config.json` |
| **Linux** | `~/.config/Claude/claude_desktop_config.json` |

#### MCP 服务器配置示例

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "claudemem-mcp",
      "args": [],
      "env": {
        "CLAUDEMEM_STORE": "~/.claude-mem/store.cmem",
        "CLAUDEMEM_PORT": "37778",
        "CLAUDEMEM_LOG": "info"
      }
    }
  }
}
```

#### 配置项说明

| 字段 | 类型 | 说明 | 示例 |
|------|------|------|------|
| `command` | `string` | MCP 服务器可执行文件路径 | `claudemem-mcp` 或 `/usr/local/bin/claudemem-mcp` |
| `args` | `array` | 命令行参数 | `["--config", "/path/to/config.yml"]` |
| `env` | `object` | 环境变量 | `{"CLAUDEMEM_STORE": "/data/mem.cmem"}` |

#### 常见配置场景

**场景 1：默认配置（推荐）**

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "claudemem-mcp",
      "args": []
    }
  }
}
```

使用默认存储路径 `~/.claude-mem/store.cmem` 和默认端口 37778。

**场景 2：自定义存储位置**

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "claudemem-mcp",
      "args": [],
      "env": {
        "CLAUDEMEM_STORE": "/path/to/custom/store.cmem"
      }
    }
  }
}
```

**场景 3：调试模式**

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "claudemem-mcp",
      "args": [],
      "env": {
        "CLAUDEMEM_LOG": "debug",
        "RUST_LOG": "claudemem_mcp=trace"
      }
    }
  }
}
```

### systemd 服务配置

如果使用 systemd 管理 ClaudeMem 守护进程，可创建服务文件：

#### 服务文件示例

```ini
[Unit]
Description=ClaudeMem MCP Server
After=network.target

[Service]
Type=simple
User=claudemem
Group=claudemem
WorkingDirectory=/var/lib/claudemem
ExecStart=/usr/local/bin/claudemem-daemon --config /etc/claudemem/daemon.yml
Restart=on-failure
RestartSec=5

# 安全加固
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/var/lib/claudemem /var/log/claudemem

# 资源限制
LimitNOFILE=65536
MemoryMax=512M

[Install]
WantedBy=multi-user.target
```

#### 安装服务

```bash
# 复制服务文件
sudo cp claudemem-daemon.service /etc/systemd/system/

# 重载 systemd
sudo systemctl daemon-reload

# 启用服务（开机自启）
sudo systemctl enable claudemem-daemon

# 启动服务
sudo systemctl start claudemem-daemon

# 查看状态
sudo systemctl status claudemem-daemon

# 查看日志
sudo journalctl -u claudemem-daemon -f
```

---

## 高级配置示例

### 生产环境配置

```yaml
# /etc/claudemem/daemon.yml

daemon:
  shutdown_timeout_secs: 60
  health_check_interval_secs: 30
  pid_file: "/var/run/claudemem/daemon.pid"
  work_dir: "/var/lib/claudemem"

logging:
  dir: "/var/log/claudemem"
  prefix: "claudemem"
  level: "info"  # 生产环境不建议使用 debug
  rotation: "daily"

api:
  host: "127.0.0.1"  # 仅监听本地，避免暴露到公网
  port: 37778
  store_path: "/var/lib/claudemem/store.cmem"
```

### 开发环境配置

```yaml
# ./claudemem.yml (项目根目录)

daemon:
  shutdown_timeout_secs: 10
  health_check_interval_secs: 5
  pid_file: "./tmp/claudemem-daemon.pid"
  work_dir: "./.claudemem"

logging:
  dir: "./log"
  prefix: "claudemem-dev"
  level: "debug"  # 开发时启用详细日志
  rotation: "none"  # 开发时不轮转，方便查看

api:
  host: "127.0.0.1"
  port: 37778
  store_path: "./.claudemem/store.cmem"
```

### 多实例配置

如果需要运行多个 ClaudeMem 实例（例如用于不同项目），需为每个实例指定不同的配置：

```yaml
# 项目A配置: ./project-a/claudemem.yml

api:
  port: 37778
  store_path: "./project-a/store.cmem"

logging:
  dir: "./project-a/logs"
  prefix: "claudemem-a"
```

```yaml
# 项目B配置: ./project-b/claudemem.yml

api:
  port: 37779
  store_path: "./project-b/store.cmem"

logging:
  dir: "./project-b/logs"
  prefix: "claudemem-b"
```

启动时指定配置文件：

```bash
# 实例 A
claudemem-daemon --config ./project-a/claudemem.yml

# 实例 B
claudemem-daemon --config ./project-b/claudemem.yml
```

---

## 配置最佳实践

### 1. 环境隔离

**开发环境** vs **生产环境**：

| 方面 | 开发环境 | 生产环境 |
|------|---------|---------|
| **日志级别** | `debug` 或 `trace` | `info` 或 `warn` |
| **日志轮转** | `none` 或 `hourly` | `daily` |
| **存储路径** | 项目目录 | 专用数据目录（如 `/var/lib/claudemem`） |
| **进程管理** | 手动启动 | systemd/supervisord |

### 2. 安全建议

**权限控制**：

```bash
# 创建专用用户
sudo useradd -r -s /bin/false claudemem

# 设置数据目录权限
sudo chown -R claudemem:claudemem /var/lib/claudemem
sudo chmod 750 /var/lib/claudemem

# 设置日志目录权限
sudo chown -R claudemem:claudemem /var/log/claudemem
sudo chmod 750 /var/log/claudemem
```

**网络隔离**：

- 生产环境仅监听 `127.0.0.1`（本地）
- 如需远程访问，使用反向代理（如 nginx）+ TLS
- 避免直接监听 `0.0.0.0` 暴露到公网

**配置文件权限**：

```bash
# 限制配置文件仅所有者可读
chmod 600 ~/.config/claudemem/daemon.yml
```

### 3. 性能优化

**WAL 大小调整**：

```bash
# 大量写入场景（批量导入）
export CLAUDEMEM_WAL_SIZE=64MB

# 低内存环境
export CLAUDEMEM_WAL_SIZE=8MB
```

**日志轮转**：

```yaml
logging:
  rotation: "size"
  max_size_mb: 100  # 单个日志文件最大 100MB
```

### 4. 备份策略

配置自动备份任务：

```bash
#!/bin/bash
# /etc/cron.daily/claudemem-backup

STORE_PATH="/var/lib/claudemem/store.cmem"
BACKUP_DIR="/backup/claudemem"
DATE=$(date +%Y%m%d)

# 创建备份目录
mkdir -p "$BACKUP_DIR"

# 复制存储文件
cp "$STORE_PATH" "$BACKUP_DIR/store-$DATE.cmem"

# 压缩旧备份（保留最近7天）
find "$BACKUP_DIR" -name "store-*.cmem" -mtime +7 -exec gzip {} \;

# 删除30天前的备份
find "$BACKUP_DIR" -name "store-*.cmem.gz" -mtime +30 -delete
```

### 5. 监控告警

**健康检查脚本**：

```bash
#!/bin/bash
# check-claudemem.sh

if ! curl -s http://127.0.0.1:37778/health > /dev/null; then
    echo "ERROR: ClaudeMem daemon is not responding"
    # 发送告警（例如通过邮件或 Slack）
    exit 1
fi

# 检查存储文件
if [ ! -f "/var/lib/claudemem/store.cmem" ]; then
    echo "ERROR: Store file not found"
    exit 1
fi

echo "OK: ClaudeMem is healthy"
exit 0
```

添加到 crontab：

```bash
# 每5分钟检查一次
*/5 * * * * /usr/local/bin/check-claudemem.sh
```

---

## 故障排查

### 问题 1：配置文件未生效

**症状**：修改了配置文件，但守护进程行为未改变。

**原因**：
1. 配置文件路径不正确
2. 配置文件格式错误
3. 守护进程未重启

**解决方案**：

```bash
# 1. 确认配置文件路径
claudemem-daemon --help | grep "config"

# 2. 验证配置文件格式
cat ~/.config/claudemem/daemon.yml

# 3. 检查 YAML 语法
python3 -c "import yaml; yaml.safe_load(open('~/.config/claudemem/daemon.yml'))"

# 4. 重启守护进程
pkill -f claudemem-daemon
claudemem-daemon --config ~/.config/claudemem/daemon.yml
```

### 问题 2：端口冲突

**症状**：启动失败，提示 "Address already in use"。

**解决方案**：

```bash
# 1. 查找占用端口的进程
lsof -i :37778

# 2. 终止旧进程
kill -9 <PID>

# 3. 或更改配置文件中的端口
# 编辑 claudemem.yml:
# api:
#   port: 37779  # 使用其他端口
```

### 问题 3：日志文件过大

**症状**：日志文件占用大量磁盘空间。

**解决方案**：

```yaml
# 1. 启用日志轮转
logging:
  rotation: "daily"  # 或 "size"

# 2. 按大小轮转
logging:
  rotation: "size"
  max_size_mb: 50

# 3. 手动清理旧日志
find /var/log/claudemem -name "*.log" -mtime +7 -delete
```

### 问题 4：权限错误

**症状**：无法创建存储文件或写入日志。

**解决方案**：

```bash
# 1. 检查目录权限
ls -ld /var/lib/claudemem
ls -ld /var/log/claudemem

# 2. 修改所有者
sudo chown -R $USER:$USER /var/lib/claudemem
sudo chown -R $USER:$USER /var/log/claudemem

# 3. 或使用当前用户目录
export CLAUDEMEM_STORE=~/.claude-mem/store.cmem
```

### 问题 5：MCP 连接失败

**症状**：Claude Desktop 无法连接到 MCP 服务器。

**诊断步骤**：

```bash
# 1. 验证 MCP 服务器可执行文件
which claudemem-mcp
claudemem-mcp --version

# 2. 手动测试 MCP 服务器
claudemem-mcp
# 应该看到 JSON-RPC 握手消息

# 3. 检查 Claude Desktop 配置
cat ~/Library/Application\ Support/Claude/claude_desktop_config.json

# 4. 检查环境变量
echo $CLAUDEMEM_STORE
echo $CLAUDEMEM_PORT

# 5. 查看日志
export CLAUDEMEM_LOG=debug
claudemem-mcp
```

**常见错误**：

| 错误信息 | 原因 | 解决方案 |
|---------|------|---------|
| `command not found` | 可执行文件不在 PATH 中 | 使用绝对路径或添加到 PATH |
| `Permission denied` | 可执行文件没有执行权限 | `chmod +x claudemem-mcp` |
| `Store file not found` | 存储文件路径错误 | 检查 `CLAUDEMEM_STORE` 环境变量 |
| `Address already in use` | 端口冲突 | 更改 `CLAUDEMEM_PORT` |

---

## 下一步

- 🔧 **[故障排查指南](./10-troubleshooting.md)** - 深入诊断和解决常见问题
- 💻 **[开发指南](./11-development.md)** - 参与项目开发和贡献
- 📖 **[架构说明](./03-architecture.md)** - 深入了解系统设计
- 🚀 **[快速开始](./02-quickstart.md)** - 5分钟上手指南
