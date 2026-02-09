# MCP 集成指南

ClaudeMem 通过 **模型上下文协议 (Model Context Protocol, MCP)** 与 Claude Code 集成,提供智能记忆管理和上下文感知能力。

## 目录

- [什么是 MCP](#什么是-mcp)
- [架构概览](#架构概览)
- [安装和配置](#安装和配置)
- [MCP 工具](#mcp-工具)
- [MCP 资源](#mcp-资源)
- [MCP 提示模板](#mcp-提示模板)
- [使用示例](#使用示例)
- [高级配置](#高级配置)
- [故障排查](#故障排查)

---

## 什么是 MCP

**模型上下文协议 (Model Context Protocol)** 是 Claude Code 用于扩展 AI 能力的开放协议。MCP 允许 AI 模型访问外部工具、资源和提示模板,实现与本地服务、API 和数据源的集成。

### MCP 的三大核心能力

| 能力 | 描述 | ClaudeMem 实现 |
|------|------|----------------|
| **Tools (工具)** | AI 可调用的函数,执行特定操作 | 4 个工具用于搜索和检索记忆 |
| **Resources (资源)** | AI 可访问的数据源 | 2 个资源提供会话和摘要数据 |
| **Prompts (提示模板)** | 预定义的提示词模式 | 4 个模板用于常见任务 |

### ClaudeMem 的 MCP 协议版本

- **协议版本**: 2025-03-26
- **传输方式**: JSON-RPC 2.0 over stdio
- **合规性**: 100% 完全合规
- **测试覆盖**: 13 个集成测试全部通过

---

## 架构概览

### 系统架构

```
┌─────────────────────────────────────────────────────────┐
│ Claude Desktop (Claude Code)                            │
│  • 用户对话界面                                          │
│  • MCP 协议客户端 (stdio)                                │
└────────────────────┬────────────────────────────────────┘
                     │ stdio (JSON-RPC 2.0)
                     ▼
┌─────────────────────────────────────────────────────────┐
│ claudemem-mcp (MCP Server)                              │
│  • 协议握手                                              │
│  • Tools API (4 工具)                                    │
│  • Resources API (2 资源)                               │
│  • Prompts API (4 模板)                                 │
└────────────────────┬────────────────────────────────────┘
                     │ HTTP REST API
                     ▼
┌─────────────────────────────────────────────────────────┐
│ claudemem-daemon (后台服务)                              │
│  • HTTP API (:37777)                                     │
│  • 存储引擎管理                                          │
│  • 缓存和连接池                                          │
└────────────────────┬────────────────────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────────────────────┐
│ claudemem-store (存储引擎)                               │
│  • .cmem 单文件格式                                      │
│  • WAL 预写日志                                          │
│  • 混合搜索引擎 (关键词 + 语义)                          │
└─────────────────────────────────────────────────────────┘
```

### 数据流

```
用户请求 → Claude Code → MCP 调用 → claudemem-mcp → Daemon API → Store
         ← 响应          ← JSON-RPC   ← HTTP JSON      ← 查询结果  ← 磁盘
```

---

## 安装和配置

### 前置条件

在开始之前,请确保您已经:

1. ✅ 完成了 [ClaudeMem 安装](./01-installation.md)
2. ✅ 启动了 `claudemem-daemon` 后台服务
3. ✅ Claude Desktop 已安装并支持 MCP 协议

### 步骤 1: 构建 MCP 服务器

如果您使用预编译二进制,可以跳过此步骤。

```bash
# 从源码构建
cargo build --release -p claudemem-mcp

# 验证构建
./target/release/claudemem-mcp --version
```

### 步骤 2: 配置 Claude Desktop

找到 Claude Desktop 的 MCP 配置文件:

| 平台 | 配置文件路径 |
|------|-------------|
| **macOS** | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| **Windows** | `%APPDATA%\Claude\claude_desktop_config.json` |
| **Linux** | `~/.config/Claude/claude_desktop_config.json` |

#### 基础配置

在配置文件中添加以下内容:

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/absolute/path/to/claudemem-mcp",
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

**路径示例**:

```bash
# macOS (Apple Silicon)
"command": "/Users/yourname/claudemem-rust/target/release/claudemem-mcp"

# macOS (Intel)
"command": "/Users/yourname/claudemem-rust/target/release/claudemem-mcp"

# Linux
"command": "/home/yourname/claudemem-rust/target/release/claudemem-mcp"

# Windows
"command": "C:\\Users\\yourname\\claudemem-rust\\target\\release\\claudemem-mcp.exe"
```

#### 配置参数说明

| 参数 | 说明 | 默认值 | 必需 |
|------|------|--------|------|
| `--daemon-url` | Daemon 服务的 HTTP 地址 | `http://localhost:37777` | 否 |
| `--server-name` | MCP 服务器名称 | `claudemem-mcp` | 否 |
| `--debug` | 启用调试日志 | `false` | 否 |

### 步骤 3: 启动 Daemon 服务

```bash
# 启动守护进程
claudemem-daemon start

# 验证服务状态
claudemem-daemon status

# 测试 HTTP API
curl http://localhost:37777/health
```

预期输出:
```json
{"status":"ok","version":"0.1.0"}
```

### 步骤 4: 重启 Claude Desktop

1. 完全退出 Claude Desktop (确保不仅仅是关闭窗口)
2. 重新启动 Claude Desktop
3. 在对话中测试 MCP 集成

### 步骤 5: 验证集成

在 Claude Code 中输入:

```
你能访问 claudemem MCP 服务器吗?有哪些可用的工具和资源?
```

如果配置成功,Claude 应该能够列出所有可用的工具、资源和提示模板。

---

## MCP 工具

ClaudeMem 提供了 **4 个 MCP 工具**,用于搜索和检索记忆。

### 工具概览

| 工具名称 | 用途 | 典型用法 | 位置 |
|---------|------|---------|------|
| `__IMPORTANT` | 搜索工作流程指南 | 查看 3 层搜索模式 | 第一步 |
| `search` | 搜索记忆索引 | 快速查找相关内容 | 第一步 |
| `timeline` | 获取上下文时间线 | 查看相关记忆的上下文 | 第二步 |
| `get_observations` | 获取完整详情 | 获取特定记忆的完整内容 | 第三步 |

### 3 层搜索工作流程

ClaudeMem 采用 **3 层搜索模式**以优化 token 使用:

```
第 1 层: search(query)
  ↓ 返回: ID 列表 (~50-100 tokens/结果)

第 2 层: timeline(anchor=ID)
  ↓ 返回: 上下文时间线

第 3 层: get_observations(ids=[...])
  ↓ 返回: 完整详情 (~500-1000 tokens/结果)
```

**为什么使用 3 层模式?**
- ✅ 节省 10x token 使用
- ✅ 快速筛选相关内容
- ✅ 按需获取完整详情
- ✅ 提供上下文感知

### 工具详细说明

#### 1. `__IMPORTANT` - 工作流程指南

**用途**: 显示推荐的 3 层搜索模式

**参数**: 无

**返回内容**: 搜索工作流程说明

**示例**:
```
调用: __IMPORTANT()
返回: 3-LAYER WORKFLOW 说明
```

#### 2. `search` - 搜索记忆

**用途**: 根据关键词搜索记忆,返回匹配结果的索引

**参数**:

| 参数 | 类型 | 必需 | 说明 | 示例 |
|------|------|------|------|------|
| `query` | string | ✅ | 搜索关键词 | `"Rust 性能优化"` |
| `limit` | number | ❌ | 最大返回数量 | `20` (默认) |
| `project` | string | ❌ | 按项目路径过滤 | `"/path/to/project"` |
| `type` | string | ❌ | 按类型过滤 | `"bugfix"`, `"decision"` |
| `obs_type` | string | ❌ | 按观察类型过滤 | `"code-changes"` |
| `dateStart` | string | ❌ | 起始日期 | `"2026-01-01"` |
| `dateEnd` | string | ❌ | 结束日期 | `"2026-12-31"` |
| `offset` | number | ❌ | 偏移量(分页) | `0` (默认) |
| `orderBy` | string | ❌ | 排序方式 | `"date"`, `"relevance"` |

**返回**: 包含 ID、标题、日期、摘要的表格

**示例用法**:
```
搜索包含 "Rust" 的记忆
search(query="Rust", limit=10)

搜索特定项目的 Bug 修复记录
search(query="性能", project="/path/to/project", type="bugfix")

搜索特定时间范围内的决策
search(query="架构", type="decision", dateStart="2026-01-01", dateEnd="2026-02-01")
```

#### 3. `timeline` - 获取时间线

**用途**: 获取特定记忆点周围的时间线上下文

**参数**:

| 参数 | 类型 | 必需 | 说明 | 示例 |
|------|------|------|------|------|
| `anchor` | number/string | ❌* | 锚点观察 ID | `12345` |
| `query` | string | ❌* | 自动查找锚点的查询 | `"某个关键词"` |
| `depth_before` | number | ❌ | 锚点之前的条目数 | `3` (默认) |
| `depth_after` | number | ❌ | 锚点之后的条目数 | `3` (默认) |
| `project` | string | ❌ | 按项目过滤 | `"/path/to/project"` |

* `anchor` 和 `query` 至少提供一个

**返回**: 按时间排序的上下文记录

**示例用法**:
```
查看特定 ID 周围的上下文
timeline(anchor=12345, depth_before=5, depth_after=5)

自动查找锚点并显示上下文
timeline(query="数据库迁移", depth_before=3, depth_after=3)
```

#### 4. `get_observations` - 获取完整详情

**用途**: 获取指定观察记录的完整内容

**参数**:

| 参数 | 类型 | 必需 | 说明 | 示例 |
|------|------|------|------|------|
| `ids` | array | ✅ | 观察 ID 数组 | `[12345, 12346, 12347]` |
| `orderBy` | string | ❌ | 排序方式 | `"date"`, `"relevance"` |
| `limit` | number | ❌ | 最大返回数量 | `10` |
| `project` | string | ❌ | 按项目过滤 | `"/path/to/project"` |

**返回**: 完整的记忆内容,包括所有字段和标签

**示例用法**:
```
获取单个记忆的完整详情
get_observations(ids=[12345])

批量获取多个记忆
get_observations(ids=[12345, 12346, 12347], orderBy="date")
```

**注意**:
- ⚠️ 始终在 `search` 筛选后再调用此工具
- ⚠️ 使用批量获取(2+ IDs)以提高效率
- ⚠️ 避免一次性获取过多详情(消耗 token)

---

## MCP 资源

ClaudeMem 提供了 **2 个 MCP 资源**,用于访问会话和摘要数据。

### 资源概览

| 资源 URI | 说明 | 数据格式 | 用途 |
|----------|------|---------|------|
| `claudemem://sessions` | 所有会话列表 | JSON 数组 | 浏览历史会话 |
| `claudemem://summaries` | 所有摘要列表 | JSON 数组 | 查看智能摘要 |

### 资源详细说明

#### 1. `claudemem://sessions` - 会话列表

**URI**: `claudemem://sessions`

**描述**: 列出存储中的所有会话

**返回格式**:
```json
[
  {
    "id": "session-abc123",
    "created": "2026-02-09T10:30:00Z",
    "memory_count": 15,
    "summary_id": "summary-xyz789"
  },
  {
    "id": "session-def456",
    "created": "2026-02-08T14:20:00Z",
    "memory_count": 8,
    "summary_id": null
  }
]
```

**字段说明**:
- `id`: 会话唯一标识符
- `created`: 会话创建时间 (ISO 8601)
- `memory_count`: 会话中的记忆数量
- `summary_id`: 关联的摘要 ID (如果有)

**使用场景**:
- 浏览所有历史会话
- 查找特定日期的会话
- 了解会话分布情况

#### 2. `claudemem://summaries` - 摘要列表

**URI**: `claudemem://summaries`

**描述**: 列出所有 AI 生成的智能摘要

**返回格式**:
```json
[
  {
    "id": "summary-xyz789",
    "session_id": "session-abc123",
    "created": "2026-02-09T12:00:00Z",
    "model": "claude-sonnet-4-20250514",
    "content": "本次会话讨论了 Rust 性能优化..."
  }
]
```

**字段说明**:
- `id`: 摘要唯一标识符
- `session_id`: 关联的会话 ID
- `created`: 摘要生成时间
- `model`: 生成摘要的 Claude 模型
- `content`: 摘要文本内容

**使用场景**:
- 快速回顾会话要点
- 跨会话主题追踪
- 生成项目报告

---

## MCP 提示模板

ClaudeMem 提供了 **4 个预定义提示模板**,用于常见任务。

### 模板概览

| 模板名称 | 用途 | 使用场景 |
|---------|------|---------|
| `summarize` | 智能摘要生成 | 总结会话或特定时间段 |
| `search-help` | 搜索辅助 | 构建有效搜索查询 |
| `session-context` | 会话上下文 | 获取当前会话的完整上下文 |
| `code-analysis` | 代码分析 | 分析代码变更和设计决策 |

### 模板详细说明

#### 1. `summarize` - 智能摘要

**名称**: `summarize`

**描述**: 生成会话或特定记忆的智能摘要

**参数**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|------|------|
| `session_id` | string | ❌ | 要摘要的会话 ID |
| `limit` | number | ❌ | 包含的记忆数量限制 |
| `focus` | string | ❌ | 摘要关注点 |

**返回**: 结构化的摘要文本

**示例用法**:
```
总结最近 10 条记忆
使用 summarize 模板,limit=10

总结特定会话
使用 summarize 模板,session_id="session-abc123"

关注性能相关的总结
使用 summarize 模板,focus="性能优化"
```

#### 2. `search-help` - 搜索辅助

**名称**: `search-help`

**描述**: 帮助构建有效的搜索查询

**参数**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|------|------|
| `topic` | string | ✅ | 搜索主题 |
| `context` | string | ❌ | 额外上下文信息 |

**返回**: 优化的搜索查询和建议

**示例用法**:
```
帮助构建关于 "数据库迁移" 的搜索
使用 search-help 模板,topic="数据库迁移"

在特定项目上下文中搜索
使用 search-help 模板,topic="API 设计",context="/path/to/project"
```

#### 3. `session-context` - 会话上下文

**名称**: `session-context`

**描述**: 获取当前会话的完整上下文,包括相关历史

**参数**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|------|------|
| `depth` | number | ❌ | 历史深度(会话数) |
| `include_summaries` | boolean | ❌ | 是否包含摘要 |

**返回**: 结构化的会话上下文

**示例用法**:
```
获取最近 5 个会话的上下文
使用 session-context 模板,depth=5

包含摘要的完整上下文
使用 session-context 模板,include_summaries=true
```

#### 4. `code-analysis` - 代码分析

**名称**: `code-analysis`

**描述**: 分析代码变更、设计决策和技术债务

**参数**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|------|------|
| `focus` | string | ❌ | 分析重点: `changes`, `decisions`, `debt` |
| `timeframe` | string | ❌ | 时间范围 |

**返回**: 代码分析报告

**示例用法**:
```
分析最近的代码变更
使用 code-analysis 模板,focus="changes"

分析设计决策
使用 code-analysis 模板,focus="decisions"

分析特定时间范围
使用 code-analysis 模板,timeframe="last-week"
```

---

## 使用示例

### 示例 1: 编程决策记录

**场景**: 在开发过程中记录和检索技术决策

```
你: 记住这个决策: 我们选择 PostgreSQL 而不是 MySQL,
    因为它有更好的 JSON 支持和并发性能

Claude: ✅ 已存储决策记忆

---

稍后...

你: 我们之前为什么选择 PostgreSQL?

Claude: [调用 search(query="PostgreSQL 决策")]
     根据记录,您选择 PostgreSQL 的原因是:
     1. 更好的 JSON 支持
     2. 优秀的并发性能
```

### 示例 2: Bug 修复跟踪

**场景**: 跟踪 Bug 修复过程和解决方案

```
你: 记录这个 bug 修复: 修复了内存泄漏问题,
    原因是未正确关闭文件句柄,解决方案是使用 RAII 模式

Claude: ✅ 已存储 bugfix 记忆

---

稍后...

你: 我们之前遇到过类似的内存泄漏吗?

Claude: [调用 search(query="内存泄漏", type="bugfix")]
     是的,之前有一次内存泄漏:
     - 原因: 未正确关闭文件句柄
     - 解决方案: 使用 RAII 模式
     - 可以参考类似思路
```

### 示例 3: 项目上下文切换

**场景**: 在多个项目间切换时快速恢复上下文

```
你: 我要切换到 claudemem-rust 项目,
    给我看这个项目最近的决策和变更

Claude: [调用 search(query="*", project="/path/to/claudemem-rust")]
     claudemem-rust 项目的最近活动:
     1. 决策: 使用 Rust 重写 (2天前)
     2. Bugfix: 修复 WAL 崩溃问题 (1天前)
     3. Feature: 实现 MCP 服务器 (今天)
```

### 示例 4: 代码审查辅助

**场景**: 在代码审查时查看相关历史决策

```
你: 帮我审查这个 PR,查看相关的设计决策

Claude: [调用 timeline(query="API 设计")]
     这是相关的上下文:
     3 天前: 决定使用 RESTful API
     2 天前: 定义了端点结构
     1 天前: 添加了认证中间件
     今天: 实现了具体的 endpoints

     [调用 get_observations(ids=[...])]
     完整决策细节: ...
```

### 示例 5: 学习笔记管理

**场景**: 记录和检索学习笔记

```
你: 记录学习笔记: Rust 的所有权系统确保内存安全,
    通过编译时检查机制,无需垃圾回收器

Claude: ✅ 已存储学习笔记

---

稍后...

你: 帮我复习 Rust 的所有权概念

Claude: [调用 search(query="Rust 所有权")]
     根据您的笔记:
     - Rust 的所有权系统确保内存安全
     - 通过编译时检查机制
     - 无需垃圾回收器

     [调用 get_observations(ids=[...])]
     完整笔记内容: ...
```

---

## 高级配置

### 环境变量

| 变量 | 说明 | 默认值 | 示例 |
|------|------|--------|------|
| `RUST_LOG` | 日志级别 | `info` | `debug`, `info`, `warn`, `error` |
| `CLAUDEMEM_STORE_PATH` | 存储文件路径 | `~/.claudemem/store.cmem` | `/custom/path/store.cmem` |
| `CLAUDEMEM_DAEMON_URL` | Daemon 服务 URL | `http://localhost:37777` | `http://localhost:8080` |

### 日志级别配置

```json
{
  "env": {
    "RUST_LOG": "debug"  // 开发环境
    // "RUST_LOG": "info"   // 生产环境
    // "RUST_LOG": "warn"   // 最少日志
  }
}
```

### 多实例配置

如果需要运行多个 ClaudeMem 实例:

```json
{
  "mcpServers": {
    "claudemem-work": {
      "command": "/path/to/claudemem-mcp",
      "args": [
        "--daemon-url", "http://localhost:37777",
        "--server-name", "claudemem-work"
      ],
      "env": {
        "CLAUDEMEM_STORE_PATH": "~/.claudemem/work.cmem"
      }
    },
    "claudemem-personal": {
      "command": "/path/to/claudemem-mcp",
      "args": [
        "--daemon-url", "http://localhost:37778",
        "--server-name", "claudemem-personal"
      ],
      "env": {
        "CLAUDEMEM_STORE_PATH": "~/.claudemem/personal.cmem"
      }
    }
  }
}
```

---

## 故障排查

### 问题 1: Claude Code 看不到 MCP 工具

**症状**: 在 Claude Code 中无法使用 claudemem 工具

**诊断步骤**:

```bash
# 1. 验证 daemon 是否运行
claudemem-daemon status

# 2. 测试 HTTP API
curl http://localhost:37777/health

# 3. 检查 MCP 服务器路径
ls -l /path/to/claudemem-mcp

# 4. 测试 MCP 服务器
/path/to/claudemem-mcp --help
```

**解决方案**:

1. 确保 daemon 正在运行
   ```bash
   claudemem-daemon start
   ```

2. 检查配置文件路径是否正确
   ```bash
   # macOS
   cat ~/Library/Application\ Support/Claude/claude_desktop_config.json

   # Windows
   type %APPDATA%\Claude\claude_desktop_config.json

   # Linux
   cat ~/.config/Claude/claude_desktop_config.json
   ```

3. 验证 MCP 服务器路径是绝对路径
   ```json
   {
     "command": "/Users/yourname/claudemem-rust/target/release/claudemem-mcp"
   }
   ```

4. 完全重启 Claude Desktop
   - macOS: Command + Q
   - Windows: 文件 → 退出
   - Linux: File → Quit

### 问题 2: 工具调用失败或超时

**症状**: 调用 MCP 工具时出错或无响应

**诊断步骤**:

```bash
# 1. 检查 daemon 日志
claudemem-daemon logs

# 2. 启用调试日志
# 在 claude_desktop_config.json 中设置:
"env": {
  "RUST_LOG": "debug"
}

# 3. 测试 daemon API
curl http://localhost:37777/api/v1/search?q=test

# 4. 检查存储文件
ls -lh ~/.claudemem/store.cmem
```

**解决方案**:

1. 重启 daemon 服务
   ```bash
   claudemem-daemon stop
   claudemem-daemon start
   ```

2. 检查端口占用
   ```bash
   # macOS/Linux
   lsof -i :37777

   # Windows
   netstat -ano | findstr :37777
   ```

3. 清理损坏的 PID 文件
   ```bash
   rm ~/.claudemem/daemon.pid
   ```

4. 更换端口
   ```bash
   claudemem-daemon start --port 37778
   ```

### 问题 3: 搜索结果不正确

**症状**: 搜索返回空结果或不相关的结果

**诊断步骤**:

```bash
# 1. 检查存储是否有数据
claudemem-cli stats

# 2. 测试搜索
claudemem-cli query "test query"

# 3. 重建索引
claudemem-cli rebuild-index
```

**解决方案**:

1. 确认存储文件有数据
   ```bash
   claudemem-cli stats
   ```

2. 使用更广泛的搜索词
   ```
   search(query="关键词")  # 而不是 search(query="很长的句子")
   ```

3. 调整搜索限制
   ```
   search(query="关键词", limit=50)  # 增加结果数量
   ```

4. 重建搜索索引
   ```bash
   claudemem-cli rebuild-index
   ```

### 问题 4: 性能问题

**症状**: MCP 响应缓慢

**诊断步骤**:

```bash
# 1. 检查存储文件大小
ls -lh ~/.claudemem/store.cmem

# 2. 测试 daemon 性能
time curl http://localhost:37777/health

# 3. 检查系统资源
top  # 或 htop
```

**解决方案**:

1. 优化存储配置
   ```toml
   # ~/.claudemem/config.toml
   [store]
   cache_size_mb = 256
   compression = true
   ```

2. 定期清理旧数据
   ```bash
   claudemem-cli cleanup --before "2026-01-01"
   ```

3. 使用更快的存储介质(如 SSD)

4. 增加系统内存

### 获取更多帮助

如果以上方法都无法解决问题:

1. **查看详细日志**
   ```bash
   # 启用 debug 日志
   export RUST_LOG=debug
   claudemem-daemon start
   ```

2. **检查已知问题**
   - 查看项目 [Issues](https://github.com/yourusername/claudemem-rust/issues)
   - 查看 [故障排查文档](./10-troubleshooting.md)

3. **提交 Bug 报告**
   - 包含详细的错误日志
   - 描述复现步骤
   - 提供系统环境信息

---

## 相关文档

- [安装指南](./01-installation.md) - 如何安装 ClaudeMem
- [快速开始](./02-quickstart.md) - 5 分钟上手指南
- [架构说明](./03-architecture.md) - 系统架构详解
- [CLI 命令参考](./04-cli-reference.md) - CLI 工具使用
- [故障排查](./10-troubleshooting.md) - 常见问题解决

---

**最后更新**: 2026-02-09
**维护者**: ClaudeMem Rust Team
**协议版本**: MCP 2025-03-26
