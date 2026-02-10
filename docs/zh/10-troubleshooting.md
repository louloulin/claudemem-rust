# 故障排查指南

ClaudeMem Rust 使用过程中常见问题的解决方案。

## 目录

- [安装问题](#安装问题)
- [构建问题](#构建问题)
- [配置问题](#配置问题)
- [运行时问题](#运行时问题)
- [性能问题](#性能问题)
- [数据问题](#数据问题)
- [集成问题](#mcp-集成问题)
- [调试技巧](#调试技巧)
- [获取帮助](#获取帮助)
- [常见错误参考](#常见错误参考)

---

## 安装问题

### 问题：未找到 Rust

**错误信息：**
```bash
bash: rustc: command not found
```

**解决方案：**

使用 rustup 安装 Rust：

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

验证安装：

```bash
rustc --version
cargo --version
```

**相关文档：** [01-安装指南.md](01-installation.md)

---

### 问题：Rust 版本过低

**错误信息：**
```
error: package `claudemem-core v0.1.0` is not compatible with Rust 1.70
```

**解决方案：**

更新 Rust 到 1.75 或更高版本：

```bash
rustup update stable
rustup default stable
```

---

### 问题：未找到 Git

**错误信息：**
```
fatal: 'git' is not recognized as an internal or external command
```

**解决方案：**

**macOS:**
```bash
xcode-select --install
```

**Ubuntu/Debian:**
```bash
sudo apt-get install git
```

**Windows:**
从 [git-scm.com](https://git-scm.com/download/win) 下载安装

---

### 问题：权限被拒绝

**错误信息：**
```
Permission denied (publickey)
fatal: Could not read from remote repository
```

**解决方案：**

配置 SSH 或使用 HTTPS：

```bash
# 使用 HTTPS 而不是 SSH
git clone https://github.com/yourusername/claudemem-rust.git
```

---

## 构建问题

### 问题：构建失败 - 依赖错误

**错误信息：**
```
error: failed to select a version for `tantivy`.
```

**解决方案：**

更新依赖并清理构建：

```bash
cargo update
cargo clean
cargo build --workspace
```

---

### 问题：构建时内存不足

**错误信息：**
```
error: could not compile `claudemem-store` (Out of memory)
```

**解决方案：**

限制并行任务数：

```bash
# 限制为 2 个并行任务
cargo build --workspace -j 2

# 或设置环境变量
export CARGO_BUILD_JOBS=2
cargo build --workspace
```

---

### 问题：macOS 链接错误

**错误信息：**
```
error: linking with `cc` failed: exit code: 1
Undefined symbols for architecture x86_64:
  "_sec_copy_duplicate_certificate"
```

**解决方案：**

安装 Xcode Command Line Tools：

```bash
xcode-select --install
sudo xcode-select -s /Library/Developer/CommandLineTools
```

---

### 问题：构建速度过慢

**症状：**
首次构建耗时超过 10 分钟。

**解决方案：**

**1. 仅构建需要的 crate：**
```bash
# 只构建 CLI
cargo build -p claudemem-cli --release

# 只构建 MCP 服务器
cargo build -p claudemem-mcp --release
```

**2. 跳过依赖构建：**
```bash
cargo build --workspace --release --no-deps
```

**3. 使用 cached build：**
```bash
# 构建 release 版本（会被缓存）
cargo build --workspace --release
```

---

## 配置问题

### 问题：配置文件未找到

**错误信息：**
```
Error: Configuration file not found: claudemem.yml
```

**解决方案：**

**1. 生成默认配置：**
```bash
claudemem-daemon --generate-config > claudemem.yml
```

**2. 检查配置文件位置：**

ClaudeMem 按以下顺序查找配置文件：

| 优先级 | 位置 |
|-------|------|
| 1 | `./claudemem.yml` 或 `./claudemem.toml` |
| 2 | `~/.config/claudemem/claudemem.yml` |
| 3 | `/etc/claudemem/claudemem.yml` |

**3. 使用环境变量指定：**
```bash
export CLAUDEMEM_CONFIG=/path/to/config.yml
```

**相关文档：** [09-配置指南.md](09-configuration.md)

---

### 问题：配置文件格式错误

**错误信息：**
```
Error: Failed to parse configuration file
```

**解决方案：**

**1. 验证 YAML 语法：**
```bash
# 使用 Python 验证
python3 -c "import yaml; yaml.safe_load(open('claudemem.yml'))"
```

**2. 检查常见错误：**
   - 缩进必须使用空格，不能使用 Tab
   - 冒号后面必须有空格
   - 列表项必须用 `-` 开头

**3. 参考配置示例：**
```yaml
daemon:
  shutdown_timeout_secs: 30
  health_check_interval_secs: 10

logging:
  dir: /var/log/claudemem
  level: info
  rotation: daily

api:
  host: 127.0.0.1
  port: 3777
  store_path: /var/lib/claudemem/store.cmem
```

---

### 问题：端口已被占用

**错误信息：**
```
Error: Failed to bind to 127.0.0.1:3777
AddrInUse
```

**解决方案：**

**1. 查找占用端口的进程：**

```bash
# macOS/Linux
lsof -i :3777

# 输出示例：
# COMMAND   PID USER   FD   TYPE  DEVICE SIZE/OFF NODE NAME
# claudemem 1234 user   3u  IPv4 0x1234      0t0  TCP *:3777
```

**2. 终止现有进程：**
```bash
kill -9 <PID>
```

**3. 或更改配置文件中的端口：**
```yaml
# claudemem.yml
api:
  port: 37779  # 使用其他端口
```

---

### 问题：日志文件过大

**症状：**
日志文件占用大量磁盘空间。

**解决方案：**

**1. 启用日志轮转：**
```yaml
logging:
  rotation: "daily"  # 每日轮转
```

**2. 按大小轮转：**
```yaml
logging:
  rotation: "size"
```

**3. 手动清理旧日志：**
```bash
find /var/log/claudemem -name "*.log" -mtime +7 -delete
```

**4. 限制日志大小：**
```yaml
logging:
  max_size_mb: 50
```

---

## 运行时问题

### 问题：存储文件未找到

**错误信息：**
```
Error: Store file not found: my-memories.cmem
```

**解决方案：**

**1. 创建存储文件：**
```bash
claudemem-cli create my-memories.cmem
```

**2. 使用完整路径：**
```bash
export CLAUDEMEM_STORE=/full/path/to/my-memories.cmem
```

**3. 或在配置文件中指定：**
```yaml
api:
  store_path: /var/lib/claudemem/store.cmem
```

---

### 问题：权限错误

**错误信息：**
```
Error: Permission denied: ./my-memories.cmem
```

**解决方案：**

**1. 检查文件权限：**
```bash
ls -la my-memories.cmem
```

**2. 修改权限：**
```bash
chmod 644 my-memories.cmem
```

**3. 修改所有者：**
```bash
sudo chown -R $USER:$USER /var/lib/claudemem
sudo chown -R $USER:$USER /var/log/claudemem
```

**4. 或使用当前用户目录：**
```bash
export CLAUDEMEM_STORE=~/.claude-mem/store.cmem
```

---

### 问题：存储文件损坏

**错误信息：**
```
Error: Invalid checksum in header
```

**解决方案：**

**1. 从备份恢复：**
```bash
# 如果有备份
cp my-memories.cmem.backup my-memories.cmem
```

**2. 尝试恢复模式：**
```bash
claudemem-cli recover my-memories.cmem
```

**3. 检查 WAL（Write-Ahead Log）：**
```bash
# 查看 WAL 状态
claudemem-cli info my-memories.cmem
```

---

### 问题：WAL 重放失败

**错误信息：**
```
Error: WAL replay failed: checksum mismatch
```

**解决方案：**

**强制 checkpoint（可能丢失最近数据）：**
```bash
claudemem-cli checkpoint --force my-memories.cmem
```

**详细说明：** WAL（预写日志）用于保证数据安全。如果 WAL 损坏，可能需要强制 checkpoint，这会丢失最近一次 checkpoint 之后的数据。

**相关文档：** [08-存储格式说明.md](08-storage-format.md#write-ahead-log-wal)

---

## 性能问题

### 问题：搜索速度慢（>200ms）

**症状：**
搜索响应时间超过 200ms。

**解决方案：**

**1. 调整 HNSW 参数：**
```toml
[search.hnsw]
ef_search = 32  # 默认值是 50，降低可提高速度
```

**2. 暂时禁用向量搜索：**
```toml
[search]
hybrid_alpha = 0.0  # 仅使用词法搜索
```

**3. 重建索引：**
```bash
claudemem-cli rebuild-index my-memories.cmem
```

**4. 检查索引状态：**
```bash
claudemem-cli info my-memories.cmem
```

**相关文档：** [03-架构说明.md](03-architecture.md#混合搜索)

---

### 问题：内存占用过高（>100MB）

**症状：**
进程内存使用超过 100MB。

**解决方案：**

**1. 降低缓存大小：**
```yaml
# claudemem.yml
performance:
  index_memory_mb: 128      # 降低索引内存
  vector_cache_mb: 64       # 降低向量缓存
  observation_cache_mb: 32  # 降低观察缓存
```

**2. 禁用 mmap：**
```yaml
performance:
  mmap_enabled: false
```

**3. 增加 checkpoint 频率：**
```yaml
store:
  checkpoint_interval_sec: 60  # 更频繁的 checkpoint
```

**4. 监控内存使用：**
```bash
# macOS/Linux
top -pid $(pgrep claudemem-daemon)

# 或使用 ps
ps aux | grep claudemem
```

---

### 问题：写入速度慢

**症状：**
每次写入耗时超过 10ms。

**解决方案：**

**1. 降低压缩级别：**
```yaml
store:
  compression_level: 1  # 快速压缩（默认是 3）
```

**2. 减小 WAL 大小：**
```yaml
store:
  wal_size_mb: 16  # 默认是 32
```

**3. 使用批量同步：**
```yaml
performance:
  sync_strategy: "batch"
  sync_interval_ms: 100
```

**相关文档：** [08-存储格式说明.md](08-storage-format.md#frame-压缩)

---

### 问题：磁盘空间不足

**症状：**
.cmem 文件增长过快。

**解决方案：**

**1. 提高压缩级别：**
```yaml
store:
  compression_level = 9  # 更好的压缩
```

**2. 生成摘要（压缩旧数据）：**
```bash
claudemem-cli summarize my-memories.cmem --compress-old
```

**3. 导出并重建：**
```bash
# 1. 导出所有数据
claudemem-cli export my-memories.cmem \
  --format json \
  --output backup.json

# 2. 创建新存储
claudemem-cli create my-memories-new.cmem

# 3. 导入数据
claudemem-cli import my-memories-new.cmem backup.json

# 4. 替换旧文件
mv my-memories-new.cmem my-memories.cmem
```

---

## MCP 集成问题

### 问题：Claude Desktop 无法连接到 MCP 服务器

**症状：**
Claude Desktop 中 ClaudeMem 工具不可用。

**诊断步骤：**

**1. 检查 daemon 是否运行：**

```bash
# macOS/Linux
ps aux | grep claudemem-daemon

# 或检查端口
lsof -i :37778
```

**2. 检查 Claude Desktop 配置：**

配置文件位置：
- **macOS:** `~/Library/Application Support/Claude/claude_desktop_config.json`
- **Windows:** `%APPDATA%\Claude\claude_desktop_config.json`
- **Linux:** `~/.config/Claude/claude_desktop_config.json`

**3. 验证配置格式：**
```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/path/to/claudemem-mcp",
      "args": [],
      "env": {
        "CLAUDEMEM_STORE": "/path/to/store.cmem",
        "CLAUDEMEM_PORT": "37778",
        "CLAUDEMEM_LOG": "info"
      }
    }
  }
}
```

**4. 启动 daemon：**

```bash
# 设置环境变量
export CLAUDEMEM_STORE=~/.claude-mem/store.cmem
export CLAUDEMEM_PORT=37778
export CLAUDEMEM_LOG=info

# 启动 daemon
claudemem-daemon --config claudemem.yml

# 或直接启动 MCP 服务器
claudemem-mcp --store ~/.claude-mem/store.cmem
```

**5. 重启 Claude Desktop：**

配置更改后需要完全重启 Claude Desktop：
- **macOS:** Cmd + Q，然后重新打开
- **Windows:** 完全退出并重新启动
- **Linux:** 完全退出并重新启动

**相关文档：** [06-MCP集成指南.md](06-mcp-integration.md)

---

### 问题：MCP 工具返回错误

**症状：**
在 Claude Desktop 中使用 ClaudeMem 工具时出现错误。

**诊断步骤：**

**1. 检查 daemon 日志：**
```bash
# 如果使用 systemd
journalctl -u claudemem-daemon -f

# 或查看日志文件
tail -f /var/log/claudemem/claudemem.log
```

**2. 测试 MCP 服务器：**

```bash
# 启动 MCP 服务器（stdio 模式）
export CLAUDEMEM_STORE=/path/to/store.cmem
claudemem-mcp --store /path/to/store.cmem

# 发送测试请求
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"test","version":"1.0.0"}}}' | claudemem-mcp --store /path/to/store.cmem
```

**3. 检查存储文件：**
```bash
claudemem-cli info /path/to/store.cmem
```

**常见错误和解决方案：**

| 错误 | 原因 | 解决方案 |
|------|------|----------|
| `Store file not found` | 存储文件不存在 | 创建存储文件 |
| `Permission denied` | 权限不足 | 修改文件权限 |
| `Invalid checksum` | 文件损坏 | 从备份恢复 |
| `Connection refused` | Daemon 未运行 | 启动 daemon |
| `Timeout` | 响应超时 | 检查日志，增加超时时间 |

---

### 问题：Claude Desktop 中无法看到 ClaudeMem

**症状：**
在 Claude Desktop 的 MCP 服务器列表中看不到 ClaudeMem。

**解决方案：**

**1. 验证配置文件路径：**
```bash
# macOS
echo ~/Library/Application\ Support/Claude/claude_desktop_config.json

# Windows
echo %APPDATA%\Claude\claude_desktop_config.json

# Linux
echo ~/.config/Claude/claude_desktop_config.json
```

**2. 检查配置文件语法：**
```bash
# 使用 Python 验证 JSON
python3 -c "import json; json.load(open('claude_desktop_config.json'))"
```

**3. 检查二进制文件路径：**
```bash
# 验证路径存在
ls -la /path/to/claudemem-mcp

# 验证可执行权限
chmod +x /path/to/claudemem-mcp
```

**4. 使用绝对路径：**
```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/usr/local/bin/claudemem-mcp",
      "args": [],
      "env": {
        "CLAUDEMEM_STORE": "/Users/username/.claude-mem/store.cmem"
      }
    }
  }
}
```

**5. 重启 Claude Desktop：**

配置更改后必须完全重启 Claude Desktop 才能生效。

---

## 调试技巧

### 启用调试日志

**方法 1：环境变量**
```bash
export CLAUDEMEM_LOG=debug
export CLAUDEMEM_LOG_FORMAT=pretty

claudemem-daemon --config claudemem.yml
```

**方法 2：配置文件**
```yaml
logging:
  level: debug
  format: pretty  # 或 json
```

**日志级别：**
- `trace` - 最详细
- `debug` - 调试信息
- `info` - 一般信息（默认）
- `warn` - 警告
- `error` - 错误

---

### 运行诊断

```bash
# 完整诊断
claudemem-cli diagnostics my-memories.cmem
```

**输出示例：**
```
✓ Store: OK
✓ WAL: OK
✓ Lex Index: OK
⚠ Vec Index: Degraded (recall: 82%)
✓ Time Index: OK

Recommendations:
- Rebuild vector index for better recall
- Consider increasing checkpoint frequency
```

---

### 检查存储信息

```bash
# 查看存储统计
claudemem-cli info my-memories.cmem
```

**输出示例：**
```
Store: my-memories.cmem
Version: 0.1.0
Size: 45.2 MB
Observations: 1,234
Sessions: 56
Summaries: 12

WAL:
  Size: 8.3 MB
  Entries: 234
  Last Checkpoint: 2026-02-09 12:34:56

Indexes:
  Lex: OK (1,234 documents)
  Vec: OK (1,234 vectors, 384 dimensions)
  Time: OK (1,234 timestamps)
```

---

### 测试搜索性能

```bash
# 测试搜索
time claudemem-cli search my-memories.cmem "query"

# 测试向量搜索
claudemem-cli search my-memories.cmem "query" --hybrid-alpha 1.0

# 测试词法搜索
claudemem-cli search my-memories.cmem "query" --hybrid-alpha 0.0
```

---

### 监控资源使用

**macOS/Linux:**
```bash
# 内存和 CPU
top -pid $(pgrep claudemem-daemon)

# 磁盘使用
du -h my-memories.cmem

# 网络连接
lsof -i :3777 -i :37778
```

**systemd 服务:**
```bash
# 查看服务状态
systemctl status claudemem-daemon

# 查看资源使用
systemctl status claudemem-daemon --no-pager

# 查看日志
journalctl -u claudemem-daemon -f
```

---

## 获取帮助

### 检查日志

**systemd 服务:**
```bash
journalctl -u claudemem-daemon -n 100
```

**文件日志:**
```bash
# 查看最近的日志
tail -n 100 /var/log/claudemem/claudemem.log

# 实时跟踪日志
tail -f /var/log/claudemem/claudemem.log
```

---

### 查看版本信息

```bash
# ClaudeMem 版本
claudemem-cli --version

# Rust 版本
rustc --version

# Cargo 版本
cargo --version

# 系统信息
uname -a  # macOS/Linux
systeminfo  # Windows
```

---

### 报告问题

**1. 收集信息：**
```bash
# 版本信息
claudemem-cli --version > debug-info.txt
rustc --version >> debug-info.txt
uname -a >> debug-info.txt

# 错误日志
journalctl -u claudemem-daemon -n 50 >> debug-info.txt

# 存储信息
claudemem-cli info ~/.claude-mem/store.cmem >> debug-info.txt
```

**2. 创建最小可复现示例：**
```bash
# 创建测试存储
claudemem-cli create test.cmem

# 执行导致问题的命令
claudemem-cli search test.cmem "query"
```

**3. 提交 Issue：**
- GitHub Issues: https://github.com/yourusername/claudemem-rust/issues
- 包含：错误信息、复现步骤、系统信息、debug-info.txt

---

### 社区支持

- **GitHub Discussions:** https://github.com/yourusername/claudemem-rust/discussions
- **文档网站:** https://docs.claudemem.com
- **Discord:** https://discord.gg/claudemem

---

## 常见错误参考

| 错误信息 | 原因 | 解决方案 |
|---------|------|----------|
| `Store file not found` | 存储文件不存在 | 使用 `create` 命令创建 |
| `Permission denied` | 权限不足 | 检查文件/目录权限 |
| `Invalid checksum` | 文件损坏 | 从备份恢复 |
| `WAL replay failed` | WAL 损坏 | 强制 checkpoint |
| `Port already in use` | 端口冲突 | 终止进程或更改端口 |
| `Configuration file not found` | 配置文件缺失 | 生成配置文件 |
| `Failed to parse configuration` | 配置语法错误 | 验证 YAML/JSON 语法 |
| `Out of memory` | 内存不足 | 降低缓存大小 |
| `Index not found` | 索引缺失 | 重建索引 |
| `Connection refused` | Daemon 未运行 | 启动 daemon |
| `Timeout` | 响应超时 | 检查日志，增加超时时间 |
| `CORS policy blocked` | CORS 配置错误 | 配置 CORS 源 |

---

## 预防性维护

### 定期备份

```bash
# 每日备份脚本
#!/bin/bash
STORE_PATH=~/.claude-mem/store.cmem
BACKUP_DIR=~/backups/claudemem
DATE=$(date +%Y%m%d)

mkdir -p "$BACKUP_DIR"
cp "$STORE_PATH" "$BACKUP_DIR/store.cmem.backup.$DATE"

# 保留最近 7 天的备份
find "$BACKUP_DIR" -name "store.cmem.backup.*" -mtime +7 -delete
```

**或使用 systemd timer:**
```ini
# /etc/systemd/system/claudemem-backup.timer
[Unit]
Description=ClaudeMem Daily Backup

[Timer]
OnCalendar=daily
Persistent=true

[Install]
WantedBy=timers.target
```

---

### 监控磁盘空间

```bash
# 检查可用空间
df -h

# 检查存储大小
du -h ~/.claude-mem/store.cmem

# 设置告警（磁盘使用 > 80%）
df -h | awk '{if ($5+0 > 80) print "WARNING: Disk usage high on "$1}'
```

---

### 定期 Checkpoint

```bash
# 手动 checkpoint
claudemem-cli checkpoint ~/.claude-mem/store.cmem

# 或在配置中设置自动 checkpoint
# claudemem.yml
store:
  checkpoint_interval_sec: 3600  # 每小时
```

---

### 定期重建索引

```bash
# 重建所有索引
claudemem-cli rebuild-index ~/.claude-mem/store.cmem

# 或仅重建向量索引
claudemem-cli rebuild-vector-index ~/.claude-mem/store.cmem
```

---

### 依赖更新

```bash
# 更新依赖
cargo update

# 检查过期的依赖
cargo outdated
```

---

## 下一步

- **[01-安装指南.md](01-installation.md)** - 安装帮助
- **[02-快速开始.md](02-quickstart.md)** - 快速上手
- **[03-架构说明.md](03-architecture.md)** - 了解架构
- **[09-配置指南.md](09-configuration.md)** - 配置调优
- **[11-开发指南.md](11-development.md)** - 开发者文档

---

## 额外资源

### 相关文档

- **[08-存储格式说明.md](08-storage-format.md)** - 深入了解存储格式
- **[06-MCP集成指南.md](06-mcp-integration.md)** - MCP 集成详解
- **[04-CLI命令参考.md](04-cli-reference.md)** - CLI 完整参考
- **[05-API参考.md](05-api-reference.md)** - HTTP API 参考

### 外部资源

- **Rust 官方文档:** https://www.rust-lang.org/zh-CN/docs
- **Cargo 工作区:** https://doc.rust-lang.org/cargo/reference/workspaces.html
- **MCP 协议:** https://modelcontextprotocol.io/
- **Tantivy 全文搜索:** https://docs.rs/tantivy/
- **HNSW 向量索引:** https://docs.rs/hnsw-rs/

---

**文档版本:** v0.1.0
**最后更新:** 2026-02-09
**维护者:** ClaudeMem Team
