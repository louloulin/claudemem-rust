# Claude Code Integration Guide

## 快速开始

Claude-Mem MCP服务器允许Claude Code直接访问您的记忆存储，提供智能上下文管理和RAG能力。

### 系统要求

- **操作系统**: macOS, Linux, Windows
- **Rust**: 1.70+ (仅构建时需要)
- **Claude Desktop**: 最新版本 (支持MCP协议)
- **磁盘空间**: ~50MB用于二进制文件

### 安装步骤

#### 1. 构建MCP服务器

```bash
# 克隆仓库
git clone https://github.com/yourusername/claudemem-rust.git
cd claudemem-rust

# 构建MCP服务器
cargo build --release -p claudemem-mcp

# 验证构建
./target/release/claudemem-mcp --version
```

#### 2. 构建守护进程 (可选但推荐)

守护进程提供后台存储服务和HTTP API：

```bash
# 构建守护进程
cargo build --release -p claudemem-daemon

# 启动守护进程
./target/release/claudemem-daemon start
```

守护进程将在 `http://localhost:37777` 启动。

#### 3. 配置Claude Desktop

找到Claude Desktop配置文件：

- **macOS**: `~/Library/Application Support/Claude/claude_desktop_config.json`
- **Windows**: `%APPDATA%\Claude\claude_desktop_config.json`
- **Linux**: `~/.config/Claude/claude_desktop_config.json`

添加以下配置：

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/absolute/path/to/target/release/claudemem-mcp",
      "args": [
        "--daemon-url", "http://localhost:37777",
        "--server-name", "claudemem-mcp"
      ],
      "env": {
        "RUST_LOG": "info",
        "CLAUDEMEM_STORE_PATH": "~/.claudemem/store.cmem"
      }
    }
  }
}
```

**路径提示**:
- 将 `/absolute/path/to/` 替换为实际路径
- macOS示例: `/Users/username/claudemem-rust/target/release/claudemem-mcp`
- Linux示例: `/home/username/claudemem-rust/target/release/claudemem-mcp`
- Windows示例: `C:\\Users\\username\\claudemem-rust\\target\\release\\claudemem-mcp.exe`

#### 4. 重启Claude Desktop

完全退出并重启Claude Desktop应用。

### 验证安装

在Claude Code中测试：

```
你: 你能访问claudemem MCP服务器吗？
Claude: 可以！我可以使用以下工具：
      - __IMPORTANT: 查看3-Layer Pattern
      - search: 搜索记忆
      - timeline: 查看时间线
      - get_observations: 获取观察记录
```

## 使用方法

### 基础操作

#### 1. 存储记忆

```
你: 记住：我喜欢用Rust编写高性能系统
Claude: ✅ 已存储记忆: "我喜欢用Rust编写高性能系统"
```

#### 2. 搜索记忆

```
你: 我之前说过关于Rust的什么？
Claude: 你提到：我喜欢用Rust编写高性能系统
```

#### 3. 查看时间线

```
你: 显示我最近的记忆时间线
Claude: [显示最近的记忆和观察记录]
```

### 高级功能

#### 使用Prompt模板

Claude-Mem提供4个预定义Prompt模板：

1. **summarize** - 智能摘要
2. **search-help** - 搜索辅助
3. **session-context** - 会话上下文
4. **code-analysis** - 代码分析

```
你: 使用summarize模板总结最近10条记忆
Claude: [基于最近的记忆生成智能摘要]
```

#### 访问资源

```
你: 显示所有会话列表
Claude: [从claudemem://sessions资源获取并显示]

你: 显示可用的摘要
Claude: [从claudemem://summaries资源获取并显示]
```

## 配置选项

### 环境变量

| 变量 | 描述 | 默认值 |
|------|------|--------|
| `RUST_LOG` | 日志级别 | `info` |
| `CLAUDEMEM_STORE_PATH` | 存储文件路径 | `~/.claudemem/store.cmem` |
| `CLAUDEMEM_DAEMON_URL` | 守护进程URL | `http://localhost:37777` |
| `CLAUDEMEM_SERVER_NAME` | 服务器名称 | `claudemem-mcp` |

### 守护进程选项

```bash
# 自定义端口
claudemem-daemon start --port 8080

# 自定义存储路径
claudemem-daemon start --store-path /custom/path/store.cmem

# 后台运行
claudemem-daemon start --detached

# 查看状态
claudemem-daemon status

# 停止守护进程
claudemem-daemon stop
```

## 故障排查

### 问题: Claude Desktop无法连接到MCP服务器

**症状**: Claude Code中看不到claudemem工具

**解决方案**:

1. 检查配置文件路径是否正确
2. 验证MCP服务器二进制文件路径
3. 检查文件权限 (可执行权限)
4. 查看Claude Desktop日志:
   - macOS: `~/Library/Logs/Claude/`
   - Windows: `%APPDATA%\Claude\logs\`
   - Linux: `~/.config/Claude/logs/`

### 问题: 守护进程无法启动

**症状**: `claudemem-daemon start` 失败

**解决方案**:

1. 检查端口占用: `lsof -i :37777` (macOS/Linux)
2. 清理PID文件: `rm ~/.claudemem/daemon.pid`
3. 查看守护进程日志: `claudemem-daemon logs`
4. 手动指定端口: `claudemem-daemon start --port 37778`

### 问题: MCP服务器响应慢

**症状**: Claude Code请求响应时间过长

**解决方案**:

1. 检查守护进程状态: `claudemem-daemon status`
2. 验证存储文件未损坏
3. 增加日志级别调试: `RUST_LOG=debug`
4. 检查系统资源使用情况

### 问题: 工具调用失败

**症状**: 特定工具返回错误

**解决方案**:

1. 验证守护进程运行中
2. 检查HTTP API可访问性: `curl http://localhost:37777/health`
3. 查看MCP服务器日志 (在Claude Desktop配置中设置 `RUST_LOG=debug`)
4. 重启守护进程和Claude Desktop

## 性能优化

### 1. 使用守护进程

守护进程提供持久化连接和缓存，显著提升性能：

```bash
# 启动守护进程
claudemem-daemon start --detached
```

### 2. 调整存储配置

编辑 `~/.claudemem/config.toml`:

```toml
[store]
# 增加缓存大小
cache_size_mb = 256

# 启用压缩
compression = true

# 调整WAL大小
wal_size_mb = 64
```

### 3. 索引优化

```bash
# 重建搜索索引
claudemem-cli rebuild-index
```

## 最佳实践

### 1. 定期备份

```bash
# 备份存储文件
cp ~/.claudemem/store.cmem ~/.claudemem/backup/store_$(date +%Y%m%d).cmem
```

### 2. 监控磁盘使用

```bash
# 检查存储文件大小
ls -lh ~/.claudemem/store.cmem

# 查看统计信息
claudemem-cli stats
```

### 3. 日志管理

```bash
# 设置合理的日志级别
export RUST_LOG=info  # 生产环境
export RUST_LOG=debug  # 调试环境
```

### 4. 安全考虑

- 存储文件包含敏感信息，设置适当权限: `chmod 600 ~/.claudemem/store.cmem`
- 在生产环境使用加密存储
- 定期更新到最新版本

## 下一步

- 查看 [API文档](./API.md) 了解详细的接口说明
- 阅读 [架构文档](./ARCHITECTURE.md) 了解系统设计
- 浏览 [示例](../examples/) 获取更多用法示例

## 获取帮助

- **GitHub Issues**: https://github.com/yourusername/claudemem-rust/issues
- **文档**: https://github.com/yourusername/claudemem-rust/blob/main/README.md
- **MCP协议**: https://modelcontextprotocol.io/

## 版本历史

- **v0.1.0-beta** (2026-02-07): 初始MCP集成
- 完整的Tools/Resources/Prompts API支持
- 端到端集成测试
- 守护进程集成

---

**最后更新**: 2026-02-08
**维护者**: Claude-Mem Rust Team
