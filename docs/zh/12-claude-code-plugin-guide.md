# ClaudeMem Claude Code 插件安装与使用指南

本文档详细介绍如何将 ClaudeMem 作为 Claude Code 插件安装和使用，包括多种安装方式、配置选项和最佳实践。

## 目录

- [概述](#概述)
- [安装方式对比](#安装方式对比)
- [方式一: 使用 MCP 配置 (推荐)](#方式一-使用-mcp-配置-推荐)
- [方式二: 使用 Claude Code 插件系统](#方式二-使用-claude-code-插件系统)
- [方式三: 使用 Claude Desktop](#方式三-使用-claude-desktop)
- [配置详解](#配置详解)
- [使用方法](#使用方法)
- [故障排查](#故障排查)
- [最佳实践](#最佳实践)

---

## 概述

ClaudeMem 提供三种与 Claude Code 集成的方式：

1. **MCP 配置** (推荐) - 直接配置 MCP 服务器，最轻量级
2. **Claude Code 插件** - 完整的插件系统，包含 hooks、commands、modes
3. **Claude Desktop** - 通过 Desktop 应用配置 MCP 服务器

---

## 安装方式对比

| 特性 | MCP 配置 | Claude Code 插件 | Claude Desktop |
|------|----------|------------------|----------------|
| 安装复杂度 | ⭐ 简单 | ⭐⭐ 中等 | ⭐ 简单 |
| 功能完整度 | ⭐⭐⭐ 完整 | ⭐⭐⭐⭐⭐ 最全 | ⭐⭐⭐ 完整 |
| 性能 | ⭐⭐⭐ 最佳 | ⭐⭐⭐ 最佳 | ⭐⭐ 良好 |
| 自动上下文 | ✅ 支持 | ✅✅ 最完善 | ✅ 支持 |
| Slash 命令 | ❌ 不支持 | ✅ 支持 | ❌ 不支持 |
| 自定义模式 | ❌ 不支持 | ✅ 支持 | ❌ 不支持 |
| 推荐场景 | 快速开始 | 生产环境 | Desktop 用户 |

---

## 方式一: 使用 MCP 配置 (推荐)

这是最简单、最轻量级的集成方式，适合快速开始使用。

### 步骤 1: 安装 ClaudeMem

#### 选项 A: 使用预编译二进制文件

```bash
# macOS (Intel)
curl -L -o claudemem.tar.gz https://github.com/yourusername/claudemem-rust/releases/latest/download/claudemem-darwin-x64.tar.gz
tar -xzf claudemem.tar.gz
sudo mv claudemem-* /usr/local/bin/

# macOS (Apple Silicon)
curl -L -o claudemem.tar.gz https://github.com/yourusername/claudemem-rust/releases/latest/download/claudemem-darwin-arm64.tar.gz
tar -xzf claudemem.tar.gz
sudo mv claudemem-* /usr/local/bin/

# Linux
curl -L -o claudemem.tar.gz https://github.com/yourusername/claudemem-rust/releases/latest/download/claudemem-linux-x64.tar.gz
tar -xzf claudemem.tar.gz
sudo mv claudemem-* /usr/local/bin/
```

#### 选项 B: 从源码构建

```bash
# 克隆仓库
git clone https://github.com/yourusername/claudemem-rust.git
cd claudemem-rust

# 构建发布版本
cargo build --release -p claudemem-mcp

# 安装到系统路径
sudo cp target/release/claudemem-mcp /usr/local/bin/
```

### 步骤 2: 配置 MCP 服务器

在 `claude_desktop_config.json` 或 `mcp_servers.json` 中添加 ClaudeMem MCP 服务器：

#### Claude Desktop 配置

**macOS:**
```bash
# 编辑配置文件
vim ~/Library/Application\ Support/Claude/claude_desktop_config.json
```

**Windows:**
```cmd
notepad %APPDATA%\Claude\claude_desktop_config.json
```

**配置内容：**

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/usr/local/bin/claudemem-mcp",
      "args": [],
      "env": {
        "CLAUDEMEM_STORE": "~/.claude-mem/store.cmem",
        "CLAUDEMEM_LOG_LEVEL": "info",
        "RUST_LOG": "info"
      }
    }
  }
}
```

#### Claude Code CLI 配置

```bash
# 编辑 MCP 服务器配置
vim ~/.claude-code/mcp_servers.json
```

配置内容与 Desktop 版本相同。

### 步骤 3: 验证安装

重启 Claude Desktop 或重新加载 Claude Code MCP 配置后，验证 MCP 服务器是否正常工作：

```bash
# 查看 MCP 工具列表
claude mcp tools

# 应该看到以下工具：
# - __IMPORTANT
# - search
# - timeline
# - get_observations
```

在 Claude 对话中测试：

```
请使用 claudemem:search 工具搜索关于 "session" 的记忆
```

---

## 方式二: 使用 Claude Code 插件系统

这是功能最完整的集成方式，包含 hooks、slash commands 和自定义模式。

### 步骤 1: 安装 claudemem-plugin

```bash
# 从源码构建
git clone https://github.com/yourusername/claudemem-rust.git
cd claudemem-rust
cargo build --release -p claudemem-plugin

# 安装到系统路径
sudo cp target/release/claudemem-plugin /usr/local/bin/
```

### 步骤 2: 安装 Claude Code 插件

```bash
# 复制插件目录到 Claude Code 插件目录
cp -r .claude-plugin ~/.claude-code/plugins/claudemem

# 或者创建符号链接
ln -s $(pwd)/.claude-plugin ~/.claude-code/plugins/claudemem
```

### 步骤 3: 配置插件

编辑插件配置：

```bash
vim ~/.claude-code/plugins/claudemem/plugin.json
```

确保配置正确：

```json
{
  "id": "claudemem",
  "name": "ClaudeMem",
  "version": "0.1.0",
  "description": "智能记忆管理插件",
  "entry": {
    "type": "stdio",
    "command": "/usr/local/bin/claudemem-plugin"
  }
}
```

### 步骤 4: 重启 Claude Code

```bash
# 重启 Claude Code 以加载插件
claude restart
```

### 验证插件安装

```
/claudemem --help
```

或使用 slash 命令：

```
/do 搜索关于 session 的记忆
```

---

## 方式三: 使用 Claude Desktop

这种方式适合主要使用 Claude Desktop 应用的用户。

### 步骤 1: 安装 Claude Desktop

从 [claude.ai/download](https://claude.ai/download) 下载并安装 Claude Desktop。

### 步骤 2: 配置 MCP 服务器

与"方式一"的 MCP 配置相同，编辑 `claude_desktop_config.json`：

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/usr/local/bin/claudemem-mcp",
      "env": {
        "CLAUDEMEM_STORE": "~/.claude-mem/store.cmem"
      }
    }
  }
}
```

### 步骤 3: 重启 Claude Desktop

完全退出并重新打开 Claude Desktop。

### 验证 MCP 功能

在 Claude Desktop 中询问：

```
请使用 claudemem:search 搜索 "configuration"
```

---

## 配置详解

### 环境变量

| 变量名 | 默认值 | 说明 |
|--------|--------|------|
| `CLAUDEMEM_STORE` | `~/.claude-mem/store.cmem` | 数据存储文件路径 |
| `CLAUDEMEM_PORT` | `37777` | Daemon HTTP 端口 |
| `CLAUDEMEM_LOG_LEVEL` | `info` | 日志级别 |
| `RUST_LOG` | - | Rust 日志配置 |
| `CLAUDEMEM_CONFIG` | - | 配置文件路径 |

### 配置文件示例

创建 `~/.config/claudemem/config.yaml`：

```yaml
daemon:
  host: "127.0.0.1"
  port: 37777

storage:
  path: "~/.claude-mem/store.cmem"
  max_size: "1GB"

search:
  enable_hybrid: true
  default_limit: 10

logging:
  level: "info"
  file: "~/.claude-mem/claudemem.log"
  rotation: "daily"
```

---

## 使用方法

### 基本命令

```bash
# 初始化存储
claudemem init

# 启动 Daemon
claudemem daemon-start

# 查看状态
claudemem status

# 搜索记忆
claudemem query "search term"
```

### 在 Claude 中使用

安装完成后，在 Claude 对话中可以直接使用：

```
# 搜索记忆
请搜索关于 "session management" 的记忆

# 查看时间线
请显示最近 24 小时的对话记录

# 标记重要信息
请将此信息标记为重要
```

---

## 故障排查

### 常见问题

#### 1. MCP 服务器无法启动

**症状**: Claude 报告无法连接到 claudemem

**解决方案**:
```bash
# 检查二进制文件是否存在
which claudemem-mcp

# 检查权限
ls -la /usr/local/bin/claudemem-mcp

# 手动测试
/usr/local/bin/claudemem-mcp --version
```

#### 2. 存储文件权限错误

**症状**: "Permission denied" 错误

**解决方案**:
```bash
# 修复权限
chmod 755 ~/.claude-mem
chmod 644 ~/.claude-mem/store.cmem
```

#### 3. 端口冲突

**症状**: "Address already in use" 错误

**解决方案**:
```bash
# 查找占用端口的进程
lsof -i :37777

# 终止进程
kill -9 <PID>

# 或使用不同端口
export CLAUDEMEM_PORT=37778
```

### 调试模式

启用详细日志记录：

```bash
export CLAUDEMEM_LOG_LEVEL=debug
export RUST_LOG=debug

# 重新运行
claudemem-mcp
```

### 获取帮助

如果问题无法解决：

1. 查看完整日志: `~/.claude-mem/claudemem.log`
2. 提交 Issue: [GitHub Issues](https://github.com/yourusername/claudemem-rust/issues)
3. 查看中文文档: `docs/zh/10-troubleshooting.md`

---

## 最佳实践

### 1. 生产环境配置

```yaml
# /etc/claudemem/config.yaml
daemon:
  host: "127.0.0.1"  # 仅本地访问
  port: 37777

storage:
  path: "/var/lib/claudemem/store.cmem"
  max_size: "10GB"
  backup: true

logging:
  level: "warn"  # 生产环境减少日志
  file: "/var/log/claudemem/claudemem.log"
  rotation: "daily"
  retention: "30d"
```

### 2. 备份策略

```bash
#!/bin/bash
# /etc/cron.daily/claudemem-backup

BACKUP_DIR="/backup/claudemem"
DATE=$(date +%Y%m%d)

# 备份数据文件
cp ~/.claude-mem/store.cmem "$BACKUP_DIR/store-$DATE.cmem"

# 保留最近 30 天的备份
find "$BACKUP_DIR" -name "store-*.cmem" -mtime +30 -delete
```

### 3. 性能优化

```yaml
# 高性能配置
search:
  enable_hybrid: true
  cache_size: "100MB"
  index_interval: "1h"

daemon:
  workers: 4
  max_connections: 100
```

### 4. 安全建议

- **文件权限**: 存储文件应设置为 `600` (仅所有者可读写)
- **网络绑定**: 生产环境应绑定到 `127.0.0.1`，避免外部访问
- **日志脱敏**: 确保日志不包含敏感信息
- **定期审计**: 定期检查访问日志和文件权限

---

## 总结

ClaudeMem 提供了多种与 Claude Code 集成的方式，从简单的 MCP 配置到完整的插件系统。根据您的需求选择合适的方式：

- **快速开始** → 使用 MCP 配置
- **完整功能** → 使用 Claude Code 插件
- **Desktop 用户** → 使用 Claude Desktop 配置

无论选择哪种方式，ClaudeMem 都能为您的 Claude 对话提供强大的记忆管理能力。

---

## 相关文档

- [安装指南](01-installation.md) - 详细安装步骤
- [MCP 集成指南](06-mcp-integration.md) - MCP 协议详情
- [插件系统指南](07-plugin-system.md) - 插件开发文档
- [故障排除](10-troubleshooting.md) - 常见问题解决
- [配置指南](09-configuration.md) - 详细配置选项

---

*文档版本: v0.1.0*
*最后更新: 2026年2月*
*ClaudeMem 版本: v0.1.0*
