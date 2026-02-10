# Claude Code 插件集成指南

**最后更新**: 2026-02-10
**ClaudeMem 版本**: v0.1.0
**Claude Code 版本要求**: 最新版

---

## 摘要

ClaudeMem 为 Claude Code 提供持久化记忆功能，包括：
- 🔍 **混合搜索** - 关键词 + 语义 + 时间搜索
- 📝 **AI 摘要** - 自动会话总结
- 💾 **单文件存储** - `.cmem` 格式，崩溃安全
- ⚡ **高性能** - 相比 TypeScript 版本 10x 启动速度，8x 内存节省

---

## 安装方式

ClaudeMem 支持两种安装方式：

| 方式 | 难度 | 时间 | 适用场景 |
|------|------|------|----------|
| **方式 1: `/plugin` 命令** | ⭐ 简单 | 2 分钟 | Claude Code 内置支持 |
| **方式 2: 手动 MCP 配置** | ⭐⭐ 中等 | 5 分钟 | 完全自定义配置 |

---

## 方式 1: 使用 `/plugin` 命令安装（推荐）

这是最简单的方式，Claude Code 会自动处理所有配置。

### 步骤 1: 安装插件

在 Claude Code 对话中运行：

```bash
/plugin install https://github.com/yourusername/claudemem-rust
```

或者如果你已经克隆了仓库：

```bash
/plugin install /path/to/claudemem-rust
```

### 步骤 2: 验证安装

安装完成后，Claude Code 会显示：

```
✅ Plugin installed: claudemem-rust
```

### 步骤 3: 启动记忆功能

在新的对话中，ClaudeMem 会自动开始工作：

```
Claude: 我会记住我们的对话内容，供后续搜索和总结使用。
```

### 故障排查

**问题**: `/plugin` 命令不存在
- **原因**: Claude Code 版本过旧
- **解决**: 更新到最新版本的 Claude Code

**问题**: 安装失败
- **原因**: 网络问题或仓库地址错误
- **解决**:
  1. 检查网络连接
  2. 确认仓库地址正确
  3. 尝试手动方式（方式 2）

---

## 方式 2: 手动 MCP 配置

如果你需要更多控制，可以手动配置 MCP 服务器。

### 步骤 1: 构建 ClaudeMem 二进制文件

#### 方式 A: 使用预编译二进制（最快）

```bash
# macOS (Apple Silicon)
curl -L https://github.com/yourusername/claudemem-rust/releases/latest/download/claudemem-mcp-aarch64-apple-darwin.tar.gz | tar xz
sudo mv claudemem-mcp /usr/local/bin/

# macOS (Intel)
curl -L https://github.com/yourusername/claudemem-rust/releases/latest/download/claudemem-mcp-x86_64-apple-darwin.tar.gz | tar xz
sudo mv claudemem-mcp /usr/local/bin/

# Linux (x86_64)
curl -L https://github.com/yourusername/claudemem-rust/releases/latest/download/claudemem-mcp-x86_64-unknown-linux-gnu.tar.gz | tar xz
sudo mv claudemem-mcp /usr/local/bin/

# 验证安装
claudemem-mcp --version
```

#### 方式 B: 从源码构建

```bash
# 克隆仓库
git clone https://github.com/yourusername/claudemem-rust.git
cd claudemem-rust

# 构建 MCP 服务器
cargo build --release -p claudemem-mcp

# 二进制文件位置
./target/release/claudemem-mcp

# 可选：添加到 PATH
sudo cp ./target/release/claudemem-mcp /usr/local/bin/
```

### 步骤 2: 启动 ClaudeMem 服务器

```bash
# 创建数据目录
mkdir -p ~/.claude-mem

# 启动服务器（默认端口 37778）
claudemem-mcp --store ~/.claude-mem/store.cmem --port 37778

# 服务器会在后台运行，输出类似：
# ClaudeMem MCP Server listening on http://127.0.0.1:37778
# Store: ~/.claude-mem/store.cmem
```

**高级启动选项**:

```bash
# 自定义端口
claudemem-mcp --store ~/.claude-mem/store.cmem --port 9999

# 调试模式
RUST_LOG=debug claudemem-mcp --store ~/.claude-mem/store.cmem

# 使用环境变量
export CLAUDEMEM_STORE=~/.claude-mem/store.cmem
export CLAUDEMEM_PORT=37778
claudemem-mcp
```

### 步骤 3: 配置 Claude Desktop

找到 Claude Desktop 配置文件：

- **macOS**: `~/Library/Application Support/Claude/claude_desktop_config.json`
- **Windows**: `%APPDATA%\Claude\claude_desktop_config.json`
- **Linux**: `~/.config/Claude/claude_desktop_config.json`

添加 MCP 服务器配置：

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "http",
      "args": [
        "127.0.0.1",
        "37778"
      ]
    }
  }
}
```

**完整配置示例**:

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "http",
      "args": ["127.0.0.1", "37778"]
    }
  },
  "globalShortcut": "Cmd+Shift+;"
}
```

### 步骤 4: 重启 Claude Desktop

1. 完全退出 Claude Desktop（确保不只是关闭窗口）
2. 重新启动 Claude Desktop
3. 在新对话中测试

### 步骤 5: 验证集成

在 Claude Code 对话中，你应该能看到：

```
我可以使用以下工具:
- __IMPORTANT: 存储重要信息
- search: 搜索记忆
- timeline: 查看时间线
- get_observations: 获取观察记录
```

---

## 使用示例

### 存储重要信息

```
你: 请记住我的项目使用 Rust 开发，数据存储格式是 .cmem

Claude: ✅ 已记录到记忆中
```

### 搜索记忆

```
你: 搜索关于数据存储的信息

Claude: 根据搜索结果，你的项目使用 .cmem 格式存储数据...
```

### 查看时间线

```
你: 显示最近 3 天的记忆时间线

Claude: 最近 3 天的活动：
- 2026-02-10: 讨论了 Rust 开发和 .cmem 格式
- ...
```

---

## 高级配置

### 环境变量

| 变量 | 默认值 | 说明 |
|------|--------|------|
| `CLAUDEMEM_STORE` | `~/.claude-mem/store.cmem` | 存储文件路径 |
| `CLAUDEMEM_PORT` | `37778` | HTTP 服务器端口 |
| `RUST_LOG` | `info` | 日志级别 (debug/info/warn/error) |

### 使用 systemd 自动启动（Linux）

创建服务文件 `/etc/systemd/system/claudemem.service`:

```ini
[Unit]
Description=ClaudeMem MCP Server
After=network.target

[Service]
Type=simple
User=yourusername
Environment="CLAUDEMEM_STORE=/home/yourusername/.claude-mem/store.cmem"
Environment="CLAUDEMEM_PORT=37778"
ExecStart=/usr/local/bin/claudemem-mcp
Restart=always
RestartSec=10

[Install]
WantedBy=multi-user.target
```

启动服务：

```bash
sudo systemctl enable claudemem
sudo systemctl start claudemem
sudo systemctl status claudemem
```

### 使用 launchd 自动启动（macOS）

创建 plist 文件 `~/Library/LaunchAgents/com.claudemem.server.plist`:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.claudemem.server</string>
    <key>ProgramArguments</key>
    <array>
        <string>/usr/local/bin/claudemem-mcp</string>
    </array>
    <key>EnvironmentVariables</key>
    <dict>
        <key>CLAUDEMEM_STORE</key>
        <string>/Users/yourusername/.claude-mem/store.cmem</string>
        <key>CLAUDEMEM_PORT</key>
        <string>37778</string>
    </dict>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
</dict>
</plist>
```

加载服务：

```bash
launchctl load ~/Library/LaunchAgents/com.claudemem.server.plist
launchctl start com.claudemem.server
```

---

## 故障排查

### 问题 1: Claude Desktop 无法连接到服务器

**症状**: Claude Code 中没有 ClaudeMem 工具

**解决方案**:

1. 检查服务器是否运行：

```bash
curl http://127.0.0.1:37778/health
```

2. 检查配置文件格式（确保 JSON 有效）

3. 重启 Claude Desktop

### 问题 2: 服务器启动失败

**症状**: `claudemem-mcp` 命令失败

**解决方案**:

1. 检查端口是否被占用：

```bash
lsof -i :37778  # macOS/Linux
netstat -ano | findstr :37778  # Windows
```

2. 更换端口：

```bash
claudemem-mcp --store ~/.claude-mem/store.cmem --port 9999
```

3. 检查存储文件权限：

```bash
chmod 644 ~/.claude-mem/store.cmem
```

### 问题 3: 记忆数据丢失

**症状**: 之前的对话记录找不到

**可能原因**:

1. 存储文件路径改变
2. 服务器未正常关闭导致数据损坏

**解决方案**:

1. 确认存储文件位置：

```bash
ls -la ~/.claude-mem/
```

2. 检查 WAL 文件：

```bash
ls -la ~/.claude-mem/store.cmem.wal
```

3. 如果 WAL 存在，重启服务器会自动恢复

### 问题 4: 性能问题

**症状**: 搜索响应慢

**解决方案**:

1. 检查存储文件大小：

```bash
du -sh ~/.claude-mem/store.cmem
```

2. 如果文件很大（>100MB），考虑归档旧数据

3. 增加内存限制（编辑配置文件）

---

## 卸载

### 使用 `/plugin` 命令安装的版本

```bash
/plugin uninstall claudemem-rust
```

### 手动安装的版本

1. 停止服务器：

```bash
# 如果使用 systemd
sudo systemctl stop claudemem

# 如果使用 launchd
launchctl unload ~/Library/LaunchAgents/com.claudemem.server.plist

# 或手动 kill
pkill claudemem-mcp
```

2. 删除二进制文件：

```bash
sudo rm /usr/local/bin/claudemem-mcp
```

3. 删除配置：

从 `claude_desktop_config.json` 中删除 `claudemem` 配置

4. （可选）删除数据：

```bash
rm -rf ~/.claude-mem
```

---

## 下一步

- 📖 [查看使用指南](./03-usage.md)
- 🏗️ [了解系统架构](./05-architecture.md)
- 🔧 [配置选项](./09-configuration.md)
- ❓ [故障排除](./10-troubleshooting.md)

---

## 相关文档

- [MCP 协议详解](./06-mcp-integration.md)
- [插件系统说明](./07-plugin-system.md)
- [存储格式](./08-storage-format.md)

---

**需要帮助？** 查看 [常见问题](./FAQ.md) 或 [故障排查指南](./10-troubleshooting.md)
