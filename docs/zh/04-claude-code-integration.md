# ClaudeMem Rust - Claude Code 集成指南

**完整教程：如何在 Claude Code 中安装和使用 ClaudeMem 插件**

---

## 目录

- [概述](#概述)
- [三种集成方式](#三种集成方式)
- [方式一：/plugin 命令安装 (推荐)](#方式一plugin-命令安装-推荐)
- [方式二：MCP 服务器配置](#方式二mcp-服务器配置)
- [方式三：Claude Code 插件目录](#方式三claude-code-插件目录)
- [配置详解](#配置详解)
- [使用示例](#使用示例)
- [故障排查](#故障排查)

---

## 概述

ClaudeMem 提供多种方式与 Claude Code 集成，让您可以：

- **持久化记忆**: 跨会话保留重要信息
- **智能检索**: 使用自然语言搜索历史记录
- **自动摘要**: AI 自动生成会话摘要
- **实时注入**: 记忆内容自动注入对话上下文

---

## 三种集成方式

| 方式 | 难度 | 推荐度 | 特点 |
|------|------|--------|------|
| **/plugin 命令** | ⭐ 简单 | ⭐⭐⭐⭐⭐ | 官方推荐，一键安装，自动配置 |
| **MCP 服务器** | ⭐⭐ 中等 | ⭐⭐⭐⭐ | 灵活性高，适合高级用户 |
| **插件目录** | ⭐⭐⭐ 复杂 | ⭐⭐⭐ | 开发调试，完全自定义 |

---

## 方式一：/plugin 命令安装 (推荐)

### 安装步骤

**Step 1**: 打开 Claude Code

```bash
# 在项目根目录启动 Claude Code
claude
```

**Step 2**: 使用 `/plugin` 命令安装

```
Claude: 你好！有什么可以帮助你？

你: /plugin install https://github.com/yourusername/claudemem-rust
```

**Step 3**: 按照提示完成配置

```
Claude: 检测到 ClaudeMem 插件，正在安装...
✅ 下载完成
✅ 依赖检查通过
✅ 配置已生成

请确认以下配置：

[claudemem]
store_path = "~/.claudemem/store.cmem"
auto_summarize = true

是否确认？(yes/no)
```

**Step 4**: 确认并测试

```
你: yes

Claude: ✅ 安装成功！

ClaudeMem 已就绪，你可以：
- 搜索记忆: "搜索之前关于 API 设计的讨论"
- 查看时间线: "显示最近的活动"
- 存储记忆: "记住：我偏好使用 Rust"

测试一下：
你: 搜索之前关于错误处理的讨论
Claude: [搜索结果...]
```

### 配置说明

`/plugin` 命令会自动：

1. 下载并编译项目
2. 安装 `claudemem-mcp` 到系统路径
3. 生成 Claude Code 配置
4. 创建默认存储文件

### 配置文件

自动生成的配置位于项目目录的 `.claude-plugin/` 下：

```
.claude-plugin/
├── plugin.json          # 插件元数据
├── config.toml          # 插件配置
├── mcp.json             # MCP 服务器配置
├── hooks/
│   └── hooks.json       # Hook 配置
└── bin/
    └── claudemem-mcp    # 编译的二进制
```

**`plugin.json` 示例**:

```json
{
  "name": "claudemem-rust",
  "version": "0.1.0",
  "description": "Persistent memory system for Claude Code",
  "author": "Your Name",
  "license": "AGPL-3.0",
  "entry_point": "bin/claudemem-mcp",
  "mcp_config": "mcp.json",
  "hooks": "hooks/hooks.json"
}
```

**`mcp.json` 示例**:

```json
{
  "mcpServers": {
    "claudemem": {
      "command": ".claude-plugin/bin/claudemem-mcp",
      "args": [
        "--store-path", "~/.claudemem/store.cmem",
        "--server-name", "claudemem"
      ],
      "env": {
        "RUST_LOG": "info",
        "CLAUDEMEM_STORE_PATH": "~/.claudemem/store.cmem"
      }
    }
  }
}
```

### 更新插件

```
你: /plugin update claudemem-rust
```

### 卸载插件

```
你: /plugin remove claudemem-rust
```

---

## 方式二：MCP 服务器配置

### 手动配置步骤

**Step 1**: 安装 ClaudeMem

参考 [安装指南](02-installation.md) 安装 `claudemem-mcp`。

**Step 2**: 找到 Claude Desktop 配置文件

| 操作系统 | 配置文件路径 |
|----------|--------------|
| **macOS** | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| **Windows** | `%APPDATA%\Claude\claude_desktop_config.json` |
| **Linux** | `~/.config/Claude/claude_desktop_config.json` |

**Step 3**: 编辑配置文件

添加以下内容到配置文件中：

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/usr/local/bin/claudemem-mcp",
      "args": [
        "--store-path", "~/.claudemem/store.cmem",
        "--server-name", "claudemem"
      ],
      "env": {
        "RUST_LOG": "info",
        "CLAUDEMEM_STORE_PATH": "~/.claudemem/store.cmem"
      }
    }
  }
}
```

**Step 4**: 保存并重启 Claude Desktop

完全退出 Claude Desktop 后重新打开。

### 完整配置示例

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/usr/local/bin/claudemem-mcp",
      "args": [
        "--store-path", "/Users/username/.claudemem/store.cmem",
        "--server-name", "claudemem",
        "--cache-size", "256"
      ],
      "env": {
        "RUST_LOG": "info",
        "CLAUDEMEM_STORE_PATH": "/Users/username/.claudemem/store.cmem",
        "CLAUDEMEM_MAX_RESULTS": "50"
      }
    },
    "filesystem": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-filesystem", "/Users/username/projects"]
    }
  }
}
```

### 使用守护进程

如需使用守护进程获得更好性能：

```bash
# 启动守护进程
claudemem-daemon start --port 37777

# 查看状态
claudemem-daemon status
```

然后更新配置文件：

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/usr/local/bin/claudemem-mcp",
      "args": [
        "--daemon-url", "http://localhost:37777",
        "--server-name", "claudemem-mcp"
      ],
      "env": {
        "RUST_LOG": "info"
      }
    }
  }
}
```

---

## 方式三：Claude Code 插件目录

### 开发调试安装

适用于开发调试或需要完全自定义配置的场景。

**Step 1**: 克隆仓库到插件目录

**macOS/Linux**:
```bash
# 找到 Claude Code 配置目录
mkdir -p ~/.config/claude/plugins
cd ~/.config/claude/plugins

# 克隆项目
git clone https://github.com/yourusername/claudemem-rust.git
```

**Windows**:
```powershell
# PowerShell
mkdir "$env:APPDATA\Claude\plugins" -Force
cd "$env:APPDATA\Claude\plugins"

git clone https://github.com/yourusername/claudemem-rust.git
```

**Step 2**: 构建项目

```bash
cd claudemem-rust

# 构建所有组件
cargo build --workspace --release

# 或仅构建 MCP 服务器
cargo build --release -p claudemem-mcp
```

**Step 3**: 创建配置文件

创建 `~/.config/claude/claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "claudemem-dev": {
      "command": "/Users/username/.config/claude/plugins/claudemem-rust/target/release/claudemem-mcp",
      "args": [
        "--store-path", "~/.claudemem/dev-store.cmem",
        "--server-name", "claudemem-dev"
      ],
      "env": {
        "RUST_LOG": "debug"
      }
    }
  }
}
```

**Step 4**: 重启 Claude Code

完全退出并重新打开 Claude Code。

### 开发调试

**查看日志**:
```bash
# 跟踪 MCP 服务器日志
RUST_LOG=debug /path/to/claudemem-mcp 2>&1 | tee mcp.log

# 或使用 tail 实时查看
tail -f ~/.claudemem/logs/daemon.log
```

**重新加载插件**:

修改代码后：
```bash
# 重新构建
cargo build --release -p claudemem-mcp

# 重启 Claude Code 以加载新版本
```

### 调试配置

创建 `.claude-plugin/debug.json`:

```json
{
  "debug": true,
  "log_level": "trace",
  "stdio_trace": true,
  "save_requests": "~/.claudemem/debug/requests.json"
}
```

---

## 配置详解

### 环境变量

| 变量 | 说明 | 默认值 |
|------|------|--------|
| `RUST_LOG` | 日志级别 | `info` |
| `CLAUDEMEM_STORE_PATH` | 存储路径 | `~/.claudemem/store.cmem` |
| `CLAUDEMEM_DAEMON_URL` | 守护进程 URL | `http://localhost:37777` |
| `CLAUDEMEM_MAX_RESULTS` | 最大搜索结果 | `50` |

### 高级配置

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/usr/local/bin/claudemem-mcp",
      "args": [
        "--store-path", "~/.claudemem/store.cmem",
        "--server-name", "claudemem",
        "--cache-size", "256",
        "--max-results", "100",
        "--search-threshold", "0.5"
      ],
      "env": {
        "RUST_LOG": "info",
        "CLAUDEMEM_STORE_PATH": "~/.claudemem/store.cmem",
        "CLAUDEMEM_MAX_RESULTS": "50"
      }
    }
  }
}
```

---

## 使用示例

### 基本用法

```
你: 你能访问我的记忆系统吗？

Claude: 可以！我可以访问 claudemem MCP 服务器，提供以下功能：
- 搜索记忆 (search)
- 查看时间线 (timeline)
- 获取观察详情 (get_observations)
- 生成摘要 (summarize)

有什么我可以帮助你的吗？
```

### 搜索记忆

```
你: 搜索之前关于 Rust 错误处理的讨论

Claude: 找到 3 条相关结果：

1. [决策] 采用 Result<T, E> 错误处理模式
   时间: 2026-02-07
   内容: 统一使用自定义错误类型 AppError，实现 From trait 自动转换...

2. [模式] Option vs Result 使用指南
   时间: 2026-02-06
   内容: 在值可能不存在时使用 Option，在操作可能失败时使用 Result...

3. [模式] 错误处理最佳实践
   时间: 2026-02-05
   内容: 使用 thiserror 库简化错误定义，为每个模块定义专用错误类型...
```

### 存储记忆

```
你: 记住：我更喜欢使用结构体而非枚举来表示配置

Claude: ✅ 已存储记忆："我更喜欢使用结构体而非枚举来表示配置"

下次你询问配置设计时，我会记得你的这个偏好。
```

### 查看时间线

```
你: 显示我最近的活动时间线

Claude: ## 最近活动 (最近 50 条)

### 2026-02-07 (今天)

#### 14:23 - 决策
ID: obs-789
内容: 采用结构体表示配置而非枚举

#### 11:15 - 工具使用
ID: obs-788
内容: 使用 claudemem 搜索功能

#### 09:00 - 会话开始
ID: sess-456
项目: "API 设计讨论"

### 2026-02-06 (昨天)

[更多条目...]
```

---

## 故障排查

### MCP 工具未显示

**症状**: 在 Claude Code 中看不到 claudemem 工具

**检查清单**:

1. 验证配置路径
```bash
# macOS
cat ~/Library/Application\ Support/Claude/claude_desktop_config.json

# 检查 JSON 语法
python3 -m json.tool ~/Library/Application\ Support/Claude/claude_desktop_config.json
```

2. 验证二进制文件
```bash
# 检查文件存在
ls -l /usr/local/bin/claudemem-mcp

# 测试执行
/usr/local/bin/claudemem-mcp --version
```

3. 查看 Claude 日志
```bash
# macOS
tail -f ~/Library/Logs/Claude/*.log
```

### 连接守护进程失败

**症状**: 工具调用时提示 "Failed to connect to daemon"

**解决方案**:

1. 检查守护进程状态
```bash
claudemem-daemon status
```

2. 重启守护进程
```bash
claudemem-daemon restart
```

3. 验证配置中的 URL
```json
{
  "mcpServers": {
    "claudemem": {
      "args": [
        "--daemon-url", "http://localhost:37777"
      ]
    }
  }
}
```

---

## 下一步

- **[架构文档](05-architecture.md)** - 深入了解系统架构
- **[API 参考](06-api-reference.md)** - 完整 API 文档
- **[故障排查](07-troubleshooting.md)** - 更多故障排除帮助

---

**最后更新**: 2026年2月10日
**版本**: v0.1.0-beta
