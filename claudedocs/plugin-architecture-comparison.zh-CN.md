# ClaudeMem Plugin 架构对比

## TypeScript claude-mem 插件架构

```
┌─────────────────────────────────────────────────────────────────┐
│                         Claude Code                              │
└──────────────────────────┬──────────────────────────────────────┘
                           │
                           │ stdio (JSON-RPC)
                           ▼
┌─────────────────────────────────────────────────────────────────┐
│              mcp-server.cjs (340KB, Node.js)                    │
│  - JSON-RPC 2.0 handler                                         │
│  - MCP Tools/Resources/Prompts API                              │
└──────────────────────────┬──────────────────────────────────────┘
                           │
                           │ HTTP (localhost:37778)
                           ▼
┌─────────────────────────────────────────────────────────────────┐
│          worker-service.cjs (1.8MB, Bun runtime)                │
│  - Storage engine (SQLite + Tantivy)                            │
│  - Search (BM25 + HNSW)                                         │
│  - Embeddings generation                                        │
└─────────────────────────────────────────────────────────────────┘

Hook 处理:
SessionStart → bun-runner.js → worker-service.cjs (context)
PostToolUse  → bun-runner.js → worker-service.cjs (observation)
Stop         → bun-runner.js → worker-service.cjs (summarize)
```

**特点**：
- ✅ 使用 stdio 模式（符合 Claude Code 插件标准）
- ✅ 单个 mcp-server.cjs 处理所有 MCP 协议
- ✅ worker-service.cjs 提供完整的存储和搜索功能
- ⚠️ 需要 Node.js/Bun 依赖
- ⚠️ 启动时间 ~500ms
- ⚠️ 内存占用 ~200MB

---

## Rust claudemem-rust 当前架构

```
┌─────────────────────────────────────────────────────────────────┐
│                         Claude Code                              │
└──────────────────────────┬──────────────────────────────────────┘
                           │
                           │ ❌ 无法直接连接（缺少 stdio 模式）
                           │
                           │     HTTP (localhost:37778)
                           ▼     ┌──────────────────────────────┐
┌───────────────────────────────┤  claudemem-daemon (Rust)      │
│  claudemem-mcp (HTTP mode)    │  - Storage (Memvid format)    │
│  ❌ 仅支持 HTTP daemon 模式   │  - Search (Tantivy)           │
│  ❌ 无法通过 .mcp.json 集成   │  - REST API                   │
└───────────────────────────────┴──────────────────────────────┘

Hook 处理:
SessionStart   → claudemem-plugin-start.sh → claudemem-plugin (Rust binary)
PostToolUse    → claudemem-plugin-observation.sh → claudemem-plugin (Rust binary)
Stop           → claudemem-plugin-summarize.sh → claudemem-plugin (Rust binary)
                                            │
                                            │ HTTP API
                                            ▼
                                    claudemem-daemon
```

**特点**：
- ✅ 性能优秀（10x 启动，8x 内存节省）
- ✅ 原生二进制，无外部依赖
- ❌ **缺少 stdio 模式支持**（关键问题！）
- ❌ 无法通过 `.mcp.json` 直接集成
- ⚠️ 需要手动启动 daemon

---

## Rust claudemem-rust 目标架构（实施后）

```
┌─────────────────────────────────────────────────────────────────┐
│                         Claude Code                              │
└──────────────────────────┬──────────────────────────────────────┘
                           │
                           │ stdio (JSON-RPC) ✅
                           ▼
┌─────────────────────────────────────────────────────────────────┐
│         claudemem-mcp --mode stdio (Rust binary, ~3MB)          │
│  - JSON-RPC 2.0 handler (stdin/stdout)                          │
│  - MCP Tools/Resources/Prompts API                              │
│  - Optional: HTTP daemon communication                          │
└──────────────────────────┬──────────────────────────────────────┘
                           │
                           │ HTTP (可选，用于后台服务)
                           ▼
┌─────────────────────────────────────────────────────────────────┐
│          claudemem-daemon (Rust binary, ~2MB)                   │
│  - Storage engine (Memvid: WAL + Data Segments)                 │
│  - Search (Tantivy BM25 + HNSW vectors)                         │
│  - REST API for hooks and external access                       │
└─────────────────────────────────────────────────────────────────┘

Hook 处理:
SessionStart   → claudemem-plugin-start.sh → claudemem-plugin (Rust binary)
PostToolUse    → claudemem-plugin-observation.sh → claudemem-plugin (Rust binary)
Stop           → claudemem-plugin-summarize.sh → claudemem-plugin (Rust binary)
                                            │
                                            │ HTTP API
                                            ▼
                                    claudemem-daemon
```

**改进**：
- ✅ **添加 `--mode stdio` 支持**（关键改进！）
- ✅ 符合 Claude Code 插件标准
- ✅ 可以通过 `.mcp.json` 直接集成
- ✅ 保持性能优势（10x 启动，8x 内存）
- ✅ 原生二进制，无外部依赖

---

## 安装流程对比

### TypeScript 版本

```bash
# 1. 通过 npm 安装（已预构建）
npm install -g claude-mem

# 2. 添加到 Claude Code
/plugin install claude-mem@marketplace

# 3. 自动启动
# ✅ 无需手动配置
# ✅ Bun runtime 自动处理
```

### Rust 版本（当前）

```bash
# 1. 克隆仓库
git clone https://github.com/yourusername/claudemem-rust.git
cd claudemem-rust

# 2. 构建二进制
cargo build --release

# 3. 手动启动 daemon
claudemem-daemon --port 37778 --store ~/.claude-mem/store.cmem

# 4. ❌ 无法通过 .mcp.json 集成（缺少 stdio 模式）
# ❌ 需要复杂的配置
```

### Rust 版本（实施后）

```bash
# 1. 下载预构建二进制
curl -L https://github.com/yourusername/claudemem-rust/releases/download/v0.1.0/claudemem-rust-macos-arm64.tar.gz | tar xz

# 2. 添加到 Claude Code
/plugin install claudemem-rust@local

# 3. 自动启动
# ✅ stdio 模式自动工作
# ✅ setup.sh 自动启动 daemon（如果需要）
```

---

## 关键差异总结

| 特性 | TypeScript | Rust (当前) | Rust (目标) |
|------|-----------|------------|------------|
| **MCP 模式** | stdio ✅ | HTTP only ❌ | stdio ✅ |
| **集成方式** | .mcp.json ✅ | 手动配置 ❌ | .mcp.json ✅ |
| **二进制大小** | 50MB bundle | 3MB | 3MB |
| **启动时间** | 500ms | 50ms | 50ms |
| **内存占用** | 200MB | 25MB | 25MB |
| **外部依赖** | Node.js/Bun | 无 | 无 |
| **跨平台** | ✅ | 需构建 | ✅ 预构建 |

---

## 实施优先级

### P0（必须完成）- 1-2 天

1. **添加 `--mode stdio` 到 claudemem-mcp**
   ```rust
   // claudemem-mcp/src/main.rs
   #[derive(Parser)]
   struct Cli {
       #[arg(long, default_value = "daemon")]
       mode: String,  // "stdio" or "daemon"

       #[arg(long)]
       daemon_url: Option<String>,
   }

   fn main() {
       let cli = Cli::parse();
       match cli.mode.as_str() {
           "stdio" => run_stdio_mode(),  // 新增
           "daemon" => run_daemon_mode(cli.daemon_url),
           _ => eprintln!("Invalid mode"),
       }
   }
   ```

2. **构建多平台二进制**
   ```bash
   # macOS ARM
   cargo build --release --target aarch64-apple-darwin -p claudemem-mcp

   # macOS Intel
   cargo build --release --target x86_64-apple-darwin -p claudemem-mcp

   # Linux x64
   cargo build --release --target x86_64-unknown-linux-gnu -p claudemem-mcp
   ```

### P1（应该完成）- 0.5-1 天

1. **更新 .mcp.json**
   ```json
   {
     "mcpServers": {
       "claudemem-rust": {
         "type": "stdio",
         "command": "${CLAUDE_PLUGIN_ROOT}/bin/claudemem-mcp",
         "args": ["--mode", "stdio", "--daemon-url", "http://localhost:37778"]
       }
     }
   }
   ```

2. **完善 setup.sh**
   - 添加 daemon 启动检查
   - 添加架构验证
   - 添加权限检查

### P2（可以延后）- 1.5-2 天

1. **更新文档**
2. **清理无用文件**
3. **添加本地化模式**

---

**创建日期**：2026-02-09
**创建者**：Ralph (Spec Writer Hat)
**相关文件**：
- `claudedocs/spec-claudemem-plugin-installation.zh-CN.md`
- `claudedocs/spec-writer-work-summary.zh-CN.md`
- `.ralph/agent/plugin-architecture-analysis.md`
