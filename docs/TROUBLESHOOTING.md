# Claude-Mem Troubleshooting Guide

## 目录

1. [安装问题](#安装问题)
2. [连接问题](#连接问题)
3. [性能问题](#性能问题)
4. [错误处理](#错误处理)
5. [调试技巧](#调试技巧)
6. [常见问题FAQ](#常见问题faq)

---

## 安装问题

### 构建失败

#### 错误: `error: linker 'cc' not found`

**原因**: 缺少C编译器

**解决方案**:

macOS:
```bash
xcode-select --install
```

Ubuntu/Debian:
```bash
sudo apt-get install build-essential
```

Fedora/RHEL:
```bash
sudo dnf groupinstall "Development Tools"
```

#### 错误: `error: Microsoft Visual C++ (MSVC) not installed`

**原因**: Windows缺少C++构建工具

**解决方案**:
1. 安装 [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
2. 或安装Visual Studio Community并选择"C++ build tools"
3. 确保勾选"Windows 10 SDK"和"C++ CMake tools"

#### 错误: `fatal error: 'openssl/ssl.h' file not found`

**原因**: 缺少OpenSSL开发库

**解决方案**:

macOS:
```bash
brew install openssl
export OPENSSL_DIR=/usr/local/opt/openssl
```

Ubuntu/Debian:
```bash
sudo apt-get install libssl-dev pkg-config
```

Fedora/RHEL:
```bash
sudo dnf install openssl-devel
```

Windows (使用vcpkg):
```bash
vcpkg install openssl:x64-windows
```

---

## 连接问题

### Claude Desktop无法连接MCP服务器

#### 症状

- Claude Code中看不到claudemem工具
- Claude Desktop启动后MCP服务器未运行
- 错误消息: "Failed to start MCP server"

#### 诊断步骤

**1. 验证配置文件**

```bash
# macOS
cat ~/Library/Application\ Support/Claude/claude_desktop_config.json

# Windows
type %APPDATA%\Claude\claude_desktop_config.json

# Linux
cat ~/.config/Claude/claude_desktop_config.json
```

**2. 检查二进制文件存在且可执行**

```bash
# 检查文件存在
ls -l /path/to/target/release/claudemem-mcp

# 检查可执行权限
chmod +x /path/to/target/release/claudemem-mcp

# 测试直接运行
/path/to/target/release/claudemem-mcp --version
```

**3. 查看Claude Desktop日志**

```bash
# macOS
tail -f ~/Library/Logs/Claude/*.log

# Windows
type %APPDATA%\Claude\logs\*.log

# Linux
tail -f ~/.config/Claude/logs/*.log
```

#### 常见原因和解决方案

**原因1**: 路径使用相对路径而非绝对路径

```json
// ❌ 错误
"command": "./target/release/claudemem-mcp"

// ✅ 正确
"command": "/Users/username/claudemem-rust/target/release/claudemem-mcp"
```

**原因2**: 路径中的反斜杠未转义 (Windows)

```json
// ❌ 错误
"command": "C:\Users\username\claudemem-mcp.exe"

// ✅ 正确
"command": "C:\\Users\\username\\claudemem-mcp.exe"
```

**原因3**: daemon-url参数缺失或错误

```json
// ✅ 正确配置
{
  "mcpServers": {
    "claudemem": {
      "command": "/path/to/claudemem-mcp",
      "args": [
        "--daemon-url", "http://localhost:37777",
        "--server-name", "claudemem-mcp"
      ]
    }
  }
}
```

### 守护进程无法启动

#### 症状

- `claudemem-daemon start` 命令失败
- 错误: "Address already in use"
- 错误: "PID file exists"

#### 诊断步骤

**1. 检查端口占用**

```bash
# macOS/Linux
lsof -i :37777
netstat -tuln | grep 37777

# Windows
netstat -ano | findstr :37777
```

**2. 检查PID文件**

```bash
# 查看PID文件
cat ~/.claudemem/daemon.pid

# 检查进程是否真的在运行
ps -p $(cat ~/.claudemem/daemon.pid)
```

**3. 测试HTTP API**

```bash
# 测试健康检查端点
curl http://localhost:37777/health

# 预期响应:
# {"status":"ok","version":"0.1.0"}
```

#### 解决方案

**方案1**: 清理僵尸PID文件

```bash
# 删除PID文件
rm ~/.claudemem/daemon.pid

# 重启守护进程
claudemem-daemon start
```

**方案2**: 使用不同端口

```bash
# 停止现有守护进程
claudemem-daemon stop

# 使用新端口启动
claudemem-daemon start --port 37778

# 更新Claude Desktop配置使用新端口
```

**方案3**: 强制终止占用进程

```bash
# 查找占用进程
ps aux | grep claudemem-daemon

# 终止进程
kill -9 <PID>

# 清理并重启
rm ~/.claudemem/daemon.pid
claudemem-daemon start
```

### MCP服务器启动但工具调用失败

#### 症状

- Claude Desktop显示claudemem工具
- 调用工具时返回错误
- 错误: "Failed to connect to daemon"

#### 诊断步骤

**1. 验证守护进程运行**

```bash
# 检查守护进程状态
claudemem-daemon status

# 输出应显示:
# ● claudemem-daemon is running (PID: xxxxx)
```

**2. 测试HTTP API端点**

```bash
# 测试健康检查
curl http://localhost:37777/health

# 测试记忆存储
curl -X POST http://localhost:37777/api/memories \
  -H "Content-Type: application/json" \
  -d '{"content":"测试记忆"}'

# 测试搜索
curl http://localhost:37777/api/search?q=测试
```

**3. 启用详细日志**

在Claude Desktop配置中设置:

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/path/to/claudemem-mcp",
      "args": [...],
      "env": {
        "RUST_LOG": "debug"
      }
    }
  }
}
```

#### 解决方案

**方案1**: 重启守护进程

```bash
claudemem-daemon stop
claudemem-daemon start
```

**方案2**: 检查存储文件权限

```bash
# 设置正确权限
chmod 600 ~/.claudemem/store.cmem
chmod 700 ~/.claudemem/
```

**方案3**: 重建损坏的存储

```bash
# 备份现有存储
cp ~/.claudemem/store.cmem ~/.claudemem/store.cmem.backup

# 创建新存储
rm ~/.claudemem/store.cmem
claudemem-daemon start
```

---

## 性能问题

### 响应缓慢

#### 症状

- 工具调用需要几秒才能响应
- 搜索操作特别慢
- Claude Code卡顿

#### 诊断步骤

**1. 测量响应时间**

```bash
# 测试守护进程响应
time curl http://localhost:37777/health

# 测试搜索性能
time curl "http://localhost:37777/api/search?q=test"
```

**2. 检查系统资源**

```bash
# CPU和内存使用
top -p $(cat ~/.claudemem/daemon.pid)

# 磁盘I/O
iostat -x 1

# 存储文件大小
ls -lh ~/.claudemem/store.cmem
```

**3. 查看搜索索引状态**

```bash
# 重建索引
claudemem-cli rebuild-index

# 查看统计信息
claudemem-cli stats
```

#### 优化方案

**方案1**: 增加缓存大小

编辑 `~/.claudemem/config.toml`:

```toml
[store]
cache_size_mb = 512  # 默认256，增加到512
```

**方案2**: 启用压缩

```toml
[store]
compression = true
compression_level = 3  # 0-9，3是速度和压缩率的良好平衡
```

**方案3**: 定期清理旧数据

```bash
# 删除30天前的记忆
claudemem-cli cleanup --days 30
```

**方案4**: 使用SSD存储

将存储文件移动到SSD:

```bash
# 移动到SSD路径
mv ~/.claudemem/store.cmem /ssd/path/claudemem/store.cmem

# 更新配置
export CLAUDEMEM_STORE_PATH=/ssd/path/claudemem/store.cmem
```

### 内存占用高

#### 症状

- 守护进程占用大量内存
- 系统变慢
- OOM错误

#### 解决方案

**方案1**: 减少缓存大小

```toml
[store]
cache_size_mb = 128  # 减少缓存
```

**方案2**: 限制WAL大小

```toml
[store]
wal_size_mb = 32  # 默认64
```

**方案3**: 定期重启守护进程

```bash
# 添加到cron
0 3 * * * /path/to/claudemem-daemon restart
```

---

## 错误处理

### JSON-RPC错误

#### 错误代码 -32601: Method not found

**原因**: 调用了不存在的MCP方法

**解决方案**:
- 检查方法名称拼写
- 查看支持的 methods: `tools/list`, `resources/list`, `prompts/list`
- 参考 [MCP规范](https://modelcontextprotocol.io/)

#### 错误代码 -32700: Parse error

**原因**: JSON格式错误

**解决方案**:
- 验证JSON格式有效性
- 检查转义字符
- 使用JSON验证工具

#### 错误代码 -32602: Invalid params

**原因**: 参数格式或类型错误

**解决方案**:
- 检查必需参数是否提供
- 验证参数类型
- 参考API文档

### 存储错误

#### 错误: "Store locked"

**原因**: 另一个进程正在使用存储文件

**解决方案**:

```bash
# 查找占用进程
lsof ~/.claudemem/store.cmem

# 停止其他守护进程实例
claudemem-daemon stop

# 等待几秒后重启
sleep 3
claudemem-daemon start
```

#### 错误: "Corrupted store"

**原因**: 存储文件损坏

**解决方案**:

```bash
# 尝试修复
claudemem-cli repair --store ~/.claudemem/store.cmem

# 如果修复失败，从备份恢复
cp ~/.claudemem/backup/store_YYYYMMDD.cmem ~/.claudemem/store.cmem
```

### 搜索错误

#### 错误: "Search index not found"

**原因**: 搜索索引缺失或损坏

**解决方案**:

```bash
# 重建索引
claudemem-cli rebuild-index
```

#### 错误: "No results found"

**原因**: 搜索条件太严格或无匹配数据

**解决方案**:

```bash
# 使用更宽松的搜索条件
curl "http://localhost:37777/api/search?q=test&limit=20"

# 查看所有记忆
curl http://localhost:37777/api/memories
```

---

## 调试技巧

### 启用详细日志

**临时启用** (用于调试):

```bash
# 在Claude Desktop配置中设置
RUST_LOG=debug
```

**永久启用**:

```bash
# 添加到shell配置 (~/.bashrc, ~/.zshrc)
export RUST_LOG=debug

# 或在守护进程配置中设置
echo "RUST_LOG=debug" >> ~/.claudemem/daemon.env
```

**日志级别**:
- `error`: 仅错误
- `warn`: 警告和错误
- `info`: 一般信息 (默认)
- `debug**: 详细调试信息
- `trace`: 最详细 (包括所有函数调用)

### 使用调试模式

**测试MCP服务器**:

```bash
# 手动启动服务器
RUST_LOG=debug /path/to/claudemem-mcp \
  --daemon-url http://localhost:37777 \
  --server-name claudemem-mcp
```

**测试守护进程**:

```bash
# 前台运行（查看详细输出）
claudemem-daemon start --foreground --debug
```

### 网络调试

**测试HTTP API**:

```bash
# 使用curl详细输出
curl -v http://localhost:37777/health

# 使用wget
wget -dv http://localhost:37777/health

# 使用httpie (更友好)
http GET http://localhost:37777/health
```

**监控网络流量**:

```bash
# 使用tcpdump
sudo tcpdump -i lo0 port 37777 -w capture.pcap

# 使用wireshark分析
wireshark capture.pcap
```

### 性能分析

**使用perf** (Linux):

```bash
# CPU性能分析
sudo perf top -p $(cat ~/.claudemem/daemon.pid)

# 生成火焰图
sudo perf record -p $(cat ~/.claudemem/daemon.pid) -g
sudo perf script | stackcollapse-perf.pl | flamegraph.pl > flamegraph.svg
```

**使用Instruments** (macOS):

```bash
# 启动Instruments
open -a Instruments

# 选择"Time Profiler"
# 附加到claudemem-daemon进程
```

---

## 常见问题FAQ

### Q: 如何完全重置Claude-Mem?

```bash
# 停止守护进程
claudemem-daemon stop

# 备份数据（如果需要）
cp -r ~/.claudemem ~/.claudemem.backup

# 删除所有数据
rm -rf ~/.claudemem

# 重新启动
claudemem-daemon start
```

### Q: 如何迁移到新机器?

```bash
# 在旧机器上
claudemem-daemon stop
tar czf claudemem-backup.tar.gz ~/.claudemem

# 在新机器上
tar xzf claudemem-backup.tar.gz -C ~
claudemem-daemon start
```

### Q: 支持多个存储文件吗?

是的，使用不同的存储路径:

```bash
# 创建多个存储
export CLAUDEMEM_STORE_PATH=~/.claudemem/work.cmem
claudemem-daemon start --name work

export CLAUDEMEM_STORE_PATH=~/.claudemem/personal.cmem
claudemem-daemon start --name personal --port 37778
```

### Q: 如何自动备份?

添加到cron:

```bash
# 编辑crontab
crontab -e

# 添加每日备份任务
0 2 * * * cp ~/.claudemem/store.cmem ~/.claudemem/backup/store_$(date +\%Y\%m\%d).cmem
```

### Q: 可以在不使用守护进程的情况下运行吗?

可以，但功能受限。MCP服务器可以独立运行，但某些高级功能（如持久化缓存、后台任务）需要守护进程。

### Q: 如何升级到新版本?

```bash
# 停止守护进程
claudemem-daemon stop

# 备份数据
cp ~/.claudemem/store.cmem ~/.claudemem/store.cmem.backup

# 拉取最新代码
git pull origin main

# 重新构建
cargo build --release

# 重启
claudemem-daemon start
```

### Q: Windows路径问题?

Windows路径使用反斜杠，需要转义:

```json
// ❌ 错误
"path": "C:\Users\username\file.txt"

// ✅ 正确
"path": "C:\\Users\\username\\file.txt"

// ✅ 或使用正斜杠
"path": "C:/Users/username/file.txt"
```

### Q: 如何减少磁盘占用?

```bash
# 压缩存储
claudemem-cli compact

# 删除旧数据
claudemem-cli cleanup --days 30

# 启用压缩（在config.toml中）
[store]
compression = true
```

---

## 获取更多帮助

- **GitHub Issues**: https://github.com/yourusername/claudemem-rust/issues
- **文档**: https://github.com/yourusername/claudemem-rust/blob/main/docs/
- **MCP规范**: https://modelcontextprotocol.io/

---

**最后更新**: 2026-02-08
**维护者**: Claude-Mem Rust Team
