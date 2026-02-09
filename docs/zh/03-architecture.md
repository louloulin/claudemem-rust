# 架构说明

**ClaudeMem Rust** - 为 Claude Code 构建的高性能记忆系统

## 概述

ClaudeMem Rust 是一个模块化、高性能的 Claude 记忆系统实现，采用 Cargo workspace 构建，包含 10 个专用 crates。该架构在保持与 TypeScript 版本功能完全兼容的同时，优先考虑类型安全、内存安全和性能。

**核心成就**: 相比 TypeScript 版本，启动速度提升 10 倍，内存使用减少 8 倍，二进制文件减小 94%。

## 系统架构

```
┌─────────────────────────────────────────────────────────┐
│                    Claude Code (Node.js)                │
│                  • Hook Scripts → Plugin System         │
└──────────────────────┬──────────────────────────────────┘
                       │ MCP / stdio
                       ▼
┌─────────────────────────────────────────────────────────┐
│                   ClaudeMem Rust                        │
│  ┌──────────────────────────────────────────────────┐  │
│  │  Entry Points                                   │  │
│  │  • MCP Server (stdio)      • CLI Tool           │  │
│  │  • HTTP API (:37777)       • Daemon             │  │
│  └──────────────────┬───────────────────────────────┘  │
│                     │                                   │
│  ┌──────────────────▼───────────────────────────────┐  │
│  │  Core Layer (claudemem-core)                     │  │
│  │  • Observations  • Summaries  • Sessions         │  │
│  │  • Events       • Adapters   • Storage Traits   │  │
│  └──────────────────┬───────────────────────────────┘  │
│                     │                                   │
│  ┌──────────────────▼───────────────────────────────┐  │
│  │  Storage Engine (claudemem-store)                │  │
│  │  • .cmem Single-File Format                      │  │
│  │  • Write-Ahead Log (WAL)                         │  │
│  │  • Hybrid Search (Tantivy + HNSW)                │  │
│  │  • Migration System                              │  │
│  └──────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────┘
```

## Workspace 结构

项目采用 Cargo workspace 组织，具有清晰的关注点分离：

```
claudemem-rust/
├── Cargo.toml                    # Workspace 配置
├── claudemem-core/               # 核心类型和 traits (基础层)
├── claudemem-store/              # 存储引擎 (持久化层)
├── claudemem-context/            # 上下文构建 (逻辑层)
├── claudemem-hats/               # Hat 系统 (编排层)
├── claudemem-api/                # HTTP REST API (接口层)
├── claudemem-mcp/                # MCP 服务器 (接口层)
├── claudemem-daemon/             # 后台守护进程 (运行层)
├── claudemem-cli/                # CLI 工具 (接口层)
├── claudemem-plugin/             # Claude Code 插件 (集成层)
├── claudemem-ffi/                # Node.js FFI 绑定 (桥接层)
└── .claude-plugin/               # 插件清单和 hooks
```

## 核心组件详解

### 1. claudemem-core (基础层)

**用途**: 核心数据结构、traits 和业务逻辑

**关键模块**:
- `memory.rs` - Memory 类型 (Pattern, Decision, Fix, Context)
- `observation.rs` - Observation 数据结构
- `session.rs` - Session 管理
- `summary.rs` - AI 生成的摘要
- `event.rs` - 内部消息传递的事件系统
- `adapters/` - 输入适配器 (Cursor, RawInput, ClaudeCode)
- `handlers/` - 业务逻辑处理器
- `hooks/` - 可扩展性 Hook 系统
- `parsers/` - 脚本解析
- `storage/` - 存储 traits 和接口

**依赖**: 无 (基础 crate)

**导出**:
```rust
pub use memory::{Memory, MemoryType};
pub use observation::{Observation, ObservationId, ObservationType};
pub use session::{Session, SessionId};
pub use summary::{Summary, SummaryId};
pub use storage::{Storage, ObservationStore, SessionStore, SummaryStore};
pub use event::{Event, EventBus, Topic};
```

### 2. claudemem-store (持久化层)

**用途**: 受 Memvid 启发的高性能存储引擎

**核心特性**:
- **单文件格式** (.cmem) - 所有数据存储在一个文件中
- **预写日志** (WAL) - 崩溃安全的事务
- **混合搜索** - Tantivy (BM25) + HNSW (向量) + RRF 排序
- **压缩** - Zstandard 实现最佳压缩比
- **迁移系统** - Schema 演进支持

**关键模块**:
- `store.rs` - 主要 MemStore 实现
- `header.rs` - 文件头编解码 (bincode + zstd)
- `wal.rs` - 预写日志实现
- `frame.rs` - Frame 压缩/解压
- `search.rs` - 混合搜索引擎
- `migration.rs` - Schema 迁移系统
- `observations/` - Observation 存储
- `sessions/` - Session 存储
- `summaries/` - Summary 存储
- `timeline.rs` - 时间线查询
- `session_manager.rs` - 活跃 session 管理
- `session_recovery.rs` - 崩溃恢复系统

**存储格式**:
```
┌─────────────────────────────────────────┐
│ Header (4KB)                            │
│ • Magic: "CMEM"  • Version  • Offsets   │
├─────────────────────────────────────────┤
│ WAL (1-64MB, circular)                  │
│ • Transaction log  • Crash recovery     │
├─────────────────────────────────────────┤
│ Data Segments                           │
│ • Observations (Zstd compressed)        │
│ • Summaries (Zstd compressed)           │
│ • Sessions                              │
├─────────────────────────────────────────┤
│ Lex Index (Tantivy)                     │
│ • Full-text search (BM25)               │
├─────────────────────────────────────────┤
│ Vec Index (HNSW)                        │
│ • Vector similarity (Cosine)            │
├─────────────────────────────────────────┤
│ Time Index                              │
│ • Timeline queries (B-tree)             │
├─────────────────────────────────────────┤
│ TOC (Table of Contents)                 │
└─────────────────────────────────────────┘
```

**依赖**:
- `claudemem-core` - 核心类型
- `tantivy` - 全文搜索
- `hnsw_rs` - 向量搜索
- `zstd` - 压缩
- `bincode` - 序列化
- `blake3` - 校验和

### 3. claudemem-mcp (MCP 服务器)

**用途**: Claude Code 集成的模型上下文协议服务器

**实现**:
- **协议**: JSON-RPC 2.0 over stdio
- **协议版本**: 2025-03-26
- **传输**: 标准输入/输出 (JSON lines)

**Tools API (4 个工具)**:
1. `__IMPORTANT` - 标记重要观察
2. `search` - 混合搜索 (关键词 + 语义 + 时间)
3. `timeline` - 按 session/时间的时间线查询
4. `get_observations` - 获取观察详情

**Resources API (2 个资源)**:
1. `sessions:///` - Session 列表和访问
2. `summaries:///` - Summary 列表和访问

**Prompts API (4 个模板)**:
1. `summarize` - 生成 session 摘要
2. `search-help` - 搜索辅助
3. `session-context` - Session 上下文注入
4. `code-analysis` - 代码分析提示

**关键模块**:
- `server.rs` - 主要 MCP 服务器实现
- `tools.rs` - Tool 处理器
- `resources.rs` - Resource 处理器
- `prompts.rs` - Prompt 模板

**依赖**:
- `claudemem-core` - 核心类型
- `claudemem-store` - 存储后端
- `async-trait` - Async 支持

### 4. claudemem-daemon (后台进程)

**用途**: 用于 HTTP API 和后台任务的长运行守护进程

**特性**:
- **HTTP 服务器** - 可配置端口的 REST API (默认: 37777)
- **进程管理** - PID 文件管理
- **信号处理** - 优雅关闭 (SIGTERM, SIGINT)
- **健康检查** - 定期健康监控
- **日志轮转** - 自动日志文件轮转
- **配置** - YAML/TOML 配置文件支持

**关键模块**:
- `daemon.rs` - 主要守护进程实现
- `config.rs` - 配置文件加载
- `health.rs` - 健康检查系统
- `pidfile.rs` - PID 文件管理
- `signal.rs` - 信号处理 (SIGTERM, SIGINT, SIGHUP)
- `http.rs` - HTTP 服务器 (基于 Axum)

**配置示例**:
```yaml
daemon:
  port: 37777
  host: "127.0.0.1"

logging:
  level: "info"
  format: "json"
  rotation: "daily"
  directory: "/var/log/claudemem"

api:
  cors_enabled: true
  max_request_size: "10MB"
```

**依赖**:
- `claudemem-store` - 存储后端
- `claudemem-api` - HTTP 路由
- `axum` - HTTP 框架
- `tokio` - Async 运行时
- `tracing` - 日志
- `serde_yaml` / `toml` - 配置解析

### 5. claudemem-cli (命令行接口)

**用途**: 面向用户的 CLI，用于存储管理和查询

**命令**:
- `init` - 初始化新存储
- `serve` - 启动 HTTP API 服务器
- `query` - 搜索记忆
- `import` - 从 TypeScript SQLite 导入
- `export` - 导出到 JSON
- `daemon-start` - 启动后台守护进程
- `daemon-stop` - 停止守护进程
- `daemon-status` - 检查守护进程状态

**核心特性**:
- 带有 emoji 图标的彩色输出
- 长时间操作的进度条
- 友好的错误消息
- 跨平台支持 (macOS, Linux, Windows)

**依赖**:
- `claudemem-store` - 存储后端
- `clap` - CLI 参数解析
- `tracing` - 日志

### 6. claudemem-api (HTTP REST API)

**用途**: 远程访问的 RESTful HTTP API

**端点**:
- `POST /api/observations` - 创建 observation
- `GET /api/observations/:id` - 获取 observation
- `GET /api/search` - 搜索 observations
- `GET /api/timeline` - 时间线查询
- `GET /api/sessions` - 列出 sessions
- `GET /api/sessions/:id` - 获取 session
- `GET /api/summaries` - 列出 summaries
- `POST /api/summaries` - 生成 summary
- `GET /health` - 健康检查

**依赖**:
- `claudemem-core` - 核心类型
- `claudemem-store` - 存储后端
- `axum` - HTTP 框架
- `tower-http` - 中间件 (CORS, tracing)

### 7. claudemem-context (上下文构建)

**用途**: 为 Claude Code 注入构建和格式化上下文

**核心特性**:
- Token 计数 (tiktoken-rs)
- 文本换行和格式化
- RAG 块构建
- 基于优先级的选择

**依赖**:
- `claudemem-core` - 核心类型
- `tiktoken-rs` - 分词
- `textwrap` - 文本格式化

### 8. claudemem-hats (编排系统)

**用途**: 受 Ralph 启发的事件驱动编排

**Hat 模式**: 每个 "hat" 是一个具有特定职责的事件处理器

**核心 Hats**:
1. **ObservationCaptureHat** - 从事件捕获观察
2. **CompressionHat** - AI 驱动的压缩/摘要
3. **StorageHat** - 持久化观察到存储
4. **RetrievalHat** - 混合搜索执行
5. **InjectionHat** - 为 Claude Code 格式化上下文

**事件流**:
```
tool.use → ObservationCaptureHat → observation.captured
         → CompressionHat → summary.created
         → StorageHat → data.committed
search.request → RetrievalHat → search.results
               → InjectionHat → context.injected
```

**依赖**:
- `claudemem-core` - 事件系统

### 9. claudemem-plugin (Claude Code 集成)

**用途**: Claude Code 插件集成层

**组件**:
- **CLI 工具** - `claudemem-plugin` 二进制
- **Wrapper 脚本** - 解析 JSON 并调用 CLI 的 shell 脚本
- **插件清单** - `.claude-plugin/plugin.json`
- **Hooks 配置** - `.claude-plugin/hooks/hooks.json`

**Hooks (4 种类型)**:
1. `setup` - 插件初始化
2. `session-start` - 新 Claude Code session
3. `post-tool-use` - 工具执行后
4. `stop` - Session 结束

**Commands (2 个斜杠命令)**:
1. `/do` - 执行代码开发任务
2. `/make-plan` - 创建实现计划

**Modes (1 个模式 + 12 个语言变体)**:
1. `code` - 代码开发模式 (英文)
2. `code--zh` - 代码开发模式 (中文)
3. ... (另外 10 个语言变体)

**Hook 流**:
```
Claude Code → hooks.json → wrapper.sh → claudemem-plugin CLI → Daemon API
```

**依赖**:
- `claudemem-core` - 核心类型
- `reqwest` - HTTP 客户端
- `clap` - CLI 解析
- `dirs` - 目录检测

### 10. claudemem-ffi (Node.js 绑定)

**用途**: 通过 napi-rs 的原生 Node.js 模块

**导出**:
- Memory 管理函数
- 搜索函数
- Session 函数
- Async/await 支持

**依赖**:
- `napi` / `napi-derive` - Node.js FFI
- `claudemem-core` - 核心类型

## Hat 系统

### 概述

Hat 系统是 ClaudeMem 的编排层，采用事件驱动架构，灵感来源于 Ralph。每个 "Hat" 是一个事件处理器，负责特定功能。

### 核心概念

**Event (事件)**: 系统中发生的任何值得记录的事情
**Topic (主题)**: 事件的分类 (如 `tool.use`, `observation.captured`)
**Hat (角色)**: 订阅特定主题的事件处理器

### Hat 注册表

```rust
pub struct HatRegistry {
    hats: Vec<Box<dyn Hat>>,
    event_bus: EventBus,
}
```

### 事件流示例

```
User executes tool
    ↓
tool.use event published
    ↓
ObservationCaptureHat receives event
    ↓
Creates observation
    ↓
Publishes observation.captured event
    ↓
CompressionHat receives event
    ↓
Generates summary
    ↓
Publishes summary.created event
    ↓
StorageHat receives event
    ↓
Persists to .cmem file
```

## 存储引擎

### .cmem 文件格式

ClaudeMem 使用单文件存储格式 `.cmem`，灵感来自 Memvid。

### 文件结构

```
┌─────────────────────────────────────────┐
│ Header (4KB)                            │
│ • Magic: "CMEM"                         │
│ • Version: 1                            │
│ • Flags                                 │
│ • Header Checksum                       │
├─────────────────────────────────────────┤
│ WAL (Write-Ahead Log)                   │
│ • Transaction entries                   │
│ • Checksums                             │
│ • Circular buffer (1-64MB)              │
├─────────────────────────────────────────┤
│ Data Segments                           │
│ • Observations (compressed)             │
│ • Summaries (compressed)                │
│ • Sessions                              │
│ • Metadata                              │
├─────────────────────────────────────────┤
│ Indexes                                 │
│ • Lexicon Index (Tantivy BM25)          │
│ • Vector Index (HNSW)                   │
│ • Time Index (B-tree)                   │
├─────────────────────────────────────────┤
│ TOC (Table of Contents)                 │
│ • Segment offsets                       │
│ • Index offsets                         │
│ • Free space map                        │
└─────────────────────────────────────────┘
```

### Write-Ahead Log (WAL)

**目的**: 确保崩溃安全

**工作原理**:
1. 所有写入先写入 WAL
2. WAL 条目包含校验和
3. 定期刷新到数据段
4. 崩溃恢复时重放 WAL

**配置**:
- 默认大小: 16MB
- 最大大小: 64MB
- 循环缓冲区

### 混合搜索

ClaudeMem 实现了三种搜索方法的融合:

1. **关键词搜索** (Tantivy BM25)
   - 精确关键词匹配
   - 词干提取和词形还原
   - 适用于精确查询

2. **语义搜索** (HNSW 向量)
   - 嵌入向量相似度
   - 余弦距离
   - 适用于概念查询

3. **时间搜索** (B-tree)
   - 时间范围过滤
   - 时间线排序
   - 适用于时间序列查询

**RRF (Reciprocal Rank Fusion)**:
```
score = 1/(k+rank_keyword) + 1/(k+rank_semantic) + time_boost
```

其中 `k` 是常数 (默认 60)

## MCP 协议实现

### 协议版本

- **标准**: Model Context Protocol
- **版本**: 2025-03-26
- **传输**: JSON-RPC 2.0 over stdio

### 握手流程

```
Client                          Server
  │                               │
  │──── initialize ──────────────>│
  │<───── capabilities ───────────│
  │──── initialized ─────────────>│
  │                               │
  │──── tools/list ─────────────>│
  │<───── tools ─────────────────│
  │                               │
  │──── resources/list ─────────>│
  │<───── resources ─────────────│
  │                               │
  │──── prompts/list ───────────>│
  │<───── prompts ───────────────│
```

### 工具实现

**search**:
```rust
pub async fn handle_search(
    query: String,
    limit: usize,
) -> Result<Vec<Observation>>
```

**timeline**:
```rust
pub async fn handle_timeline(
    session_id: Option<String>,
    start: Option<DateTime>,
    end: Option<DateTime>,
) -> Result<Vec<Observation>>
```

## 数据流

### Observation 存储流程

```
1. Claude Code 执行工具
   ↓
2. Hook 触发 (PostToolUse)
   ↓
3. Wrapper 脚本解析 JSON
   ↓
4. claudemem-plugin CLI 被调用
   ↓
5. HTTP POST 到 Daemon API
   ↓
6. MemStore.store_memory()
   ↓
7. 写入 WAL (崩溃安全)
   ↓
8. 更新索引 (Tantivy + HNSW)
   ↓
9. 压缩并持久化
   ↓
10. 返回成功
```

### 搜索流程

```
1. 用户通过 MCP 工具搜索
   ↓
2. MCP 服务器接收请求
   ↓
3. MemStore.search(query)
   ↓
4. 并行搜索:
   • Tantivy: BM25 关键词搜索
   • HNSW: 向量相似度搜索
   • Time: 时间过滤
   ↓
5. RRF (Reciprocal Rank Fusion)
   ↓
6. 按组合分数排序
   ↓
7. 返回 top N 结果
```

### Session 管理流程

```
1. Claude Code 启动新 session
   ↓
2. SessionStart hook 触发
   ↓
3. 创建 Session 记录
   ↓
4. SessionManager 跟踪活跃 session
   ↓
5. Observations 链接到 session_id
   ↓
6. Session 结束 → 生成 Summary
   ↓
7. 标记 session 为完成
```

## 性能特征

### 基准测试 (对比 TypeScript)

| 指标 | TypeScript | Rust | 提升 |
|------|-----------|------|------|
| **启动时间** | ~500ms | ~50ms | **10x 更快** |
| **内存使用** | ~200MB | ~25MB | **8x 更少** |
| **二进制大小** | ~50MB | ~3MB | **94% 更小** |
| **写入吞吐** | ~500 ops/s | ~5000 ops/s | **10x 更快** |
| **搜索延迟** | ~200ms | ~50ms | **4x 更快** |

### 存储效率

- **压缩**: Zstandard 实现 3-5x 压缩比
- **索引大小**: Tantivy 索引约为数据大小的 10%
- **WAL 开销**: 循环 WAL 限制为 64MB

### 并发

- **无锁读取**: 多个并发搜索
- **写入串行化**: 单写入器保证 WAL 一致性
- **异步 I/O**: 基于 Tokio 的异步操作

## 安全考虑

### 当前安全态势

✅ **类型安全**: Rust 防止内存腐败漏洞
✅ **输入验证**: 所有输入在 API 边界验证
✅ **SQL 注入**: 不适用 (无 SQL 数据库)
✅ **XSS**: 不适用 (无 Web UI)

⚠️ **已知依赖**:
- `bincode 1.3.3` - 不再维护 (v0.1.0 可接受，计划 v0.2.0 升级)
- `lru 0.12.5` - 通过 tantivy 上游 (无直接修复可用)

**文档位置**: `SECURITY.md`

## 扩展点

### 1. 自定义适配器

实现 `Adapter` trait 添加新输入源:

```rust
pub trait Adapter: Send + Sync {
    fn adapt(&self, input: &str) -> Result<Observation, AdapterError>;
}
```

### 2. 自定义 Hooks

实现 `Hook` trait 添加事件处理器:

```rust
pub trait Hook: Send + Sync {
    fn execute(&self, ctx: &HookContext) -> Result<HookResponse, HookError>;
}
```

### 3. 自定义 Hats

实现 `Hat` trait 添加事件处理器:

```rust
pub trait Hat: Send + Sync {
    fn subscriptions(&self) -> Vec<Topic>;
    fn handle(&self, event: &Event) -> Result<(), HatError>;
}
```

### 4. 存储后端

实现存储 traits 添加后端:

```rust
pub trait ObservationStore: Send + Sync {
    fn store_memory(&mut self, memory: Memory) -> Result<(), StorageError>;
    fn get_memory(&self, id: &str) -> Result<Option<Memory>, StorageError>;
}
```

## 迁移策略

### 从 TypeScript 到 Rust

项目包含完整的迁移工具:

```bash
# 从 TypeScript SQLite 数据库导入
claudemem import --path ~/.claude-mem/database.db --store migrated.cmem
```

**迁移特性**:
- 从 TypeScript 版本读取 SQLite 数据库
- 转换所有 observations, sessions, summaries
- 保留时间戳和元数据
- 验证数据完整性
- 创建兼容的 .cmem 文件

## 测试策略

### 单元测试 (309 测试)

- **claudemem-store**: 90 测试 - 存储引擎, WAL, 搜索
- **claudemem-core**: 61 测试 - 核心类型, traits, handlers
- **claudemem-mcp**: 13 测试 - MCP 协议合规性
- **claudemem-api**: 22 测试 - HTTP 端点
- **claudemem-context**: 19 测试 - 上下文构建
- **claudemem-daemon**: 29 测试 - 守护进程生命周期
- **claudemem-hats**: 3 测试 - Hat 系统
- **其他**: 72 测试

### 集成测试 (41 测试)

- 插件结构验证
- Hook 系统功能
- MCP 协议合规性
- 数据持久化验证
- 跨平台兼容性

### 测试覆盖率

**目标**: >90% 代码覆盖率
**当前**: ~85% (由 tarpaulin 测量)

## 部署模型

### 1. 独立 CLI

```bash
claudemem serve --store ~/.claude-mem/store.cmem --port 37777
```

### 2. 后台守护进程

```bash
claudemem daemon-start --store ~/.claude-mem/store.cmem
# 由 systemd/supervisord 管理
```

### 3. Claude Code 插件

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "claudemem-mcp",
      "args": ["--store", "~/.claude-mem/store.cmem"]
    }
  }
}
```

## 监控和可观测性

### 日志

**框架**: `tracing` + `tracing-subscriber`

**日志级别**:
- ERROR - 严重故障
- WARN - 警告条件
- INFO - 信息消息
- DEBUG - 详细诊断
- TRACE - 非常详细的跟踪

**日志格式**:
- JSON (用于日志聚合)
- Pretty (用于开发)

### 指标 (计划 v0.2.0)

- 请求延迟 (p50, p95, p99)
- 吞吐量 (ops/sec)
- 错误率
- 存储指标 (WAL 大小, 索引大小)

## 未来增强

### v0.2.0 路线图

1. **指标导出** - Prometheus/OpenTelemetry 支持
2. **复制** - 多节点复制实现 HA
3. **分片** - 大数据集的水平扩展
4. **替代后端** - S3, PostgreSQL, Redis
5. **Web UI** - 浏览器查看器 (像 TypeScript 版本)
6. **实时更新** - WebSocket 支持实时更新

---

**结论**: ClaudeMem Rust 提供了一个坚实的、生产就绪的基础，具有清晰的扩展点用于未来增强。模块化架构使组件能够独立演进，同时保持向后兼容。
