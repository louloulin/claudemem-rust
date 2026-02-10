# ClaudeMem - 开发指南

欢迎参与 ClaudeMem 的开发！这份指南将帮助您设置开发环境、理解项目结构、并做出高质量的贡献。

## 目录

- [开发环境设置](#开发环境设置)
- [项目结构](#项目结构)
- [构建和测试](#构建和测试)
- [代码风格](#代码风格)
- [贡献流程](#贡献流程)
- [调试技巧](#调试技巧)
- [扩展开发](#扩展开发)

---

## 开发环境设置

### 前置要求

在开始开发之前，请确保您的开发环境满足以下要求：

- **Rust 工具链**: 1.70 或更高版本
- **Git**: 用于版本控制
- **IDE/编辑器**: 推荐 VS Code + rust-analyzer，或 IntelliJ IDEA
- **系统**: 支持 macOS、Linux 和 Windows

### 安装 Rust

如果您还没有安装 Rust，请使用 rustup 安装：

```bash
# macOS/Linux
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Windows
# 下载并运行 https://rustup.rs/
```

安装完成后，验证您的版本：

```bash
rustc --version
cargo --version
```

### 克隆仓库

```bash
git clone https://github.com/yourusername/claudemem-rust.git
cd claudemem-rust
```

### 安装开发依赖

项目使用一些开发工具来确保代码质量：

```bash
# 安装格式化工具
rustup component add rustfmt

# 安装 linter
rustup component add clippy

# 验证安装
cargo fmt --version
cargo clippy --version
```

### IDE 配置

#### VS Code

推荐安装以下扩展：

- **rust-analyzer**: Rust 语言服务器
- **CodeLLDB**: 调试支持
- **Better TOML**: Cargo.toml 语法高亮
- **Error Lens**: 内联错误显示

配置 `.vscode/settings.json`：

```json
{
  "rust-analyzer.cargo.features": "all",
  "rust-analyzer.checkOnSave.command": "clippy",
  "rust-analyzer.cargo.loadOutDirsFromCheck": true,
  "files.watcherExclude": {
    "**/target": true
  }
}
```

#### IntelliJ IDEA

- 安装 **Rust 插件**
- 启用 **Cargo.toml** 支持
- 配置 **Rust toolchain** 位置

---

## 项目结构

ClaudeMem 是一个 Cargo workspace 项目，包含多个相关的 crates。理解这个结构对开发至关重要。

### Workspace 概览

```
claudemem-rust/
├── Cargo.toml              # Workspace 配置
├── Cargo.lock              # 依赖锁定文件
├── claudemem-core/         # 核心数据结构和存储引擎
├── claudemem-context/      # 上下文构建和 token 管理
├── claudemem-store/        # 存储抽象和实现
├── claudemem-hats/         # 上下文 hats 系统
├── claudemem-api/          # REST API 服务器
├── claudemem-ffi/          # FFI 绑定（Node.js）
├── claudemem-cli/          # 命令行工具
├── claudemem-daemon/       # 守护进程
├── claudemem-mcp/          # MCP 服务器
└── claudemem-plugin/       # Claude Code 插件
```

### Crate 说明

#### claudemem-core

**职责**: 核心数据结构和存储引擎

**主要功能**:
- `Memory` 和 `Observation` 数据模型
- WAL (Write-Ahead Log) 实现
- 数据段 (Data Segment) 管理
- 索引和搜索
- 压缩和序列化

**关键文件**:
- `src/lib.rs` - 公共 API
- `src/storage/` - 存储层实现
- `src/models/` - 数据模型

**依赖**:
- `tokio` - 异步运行时
- `serde` - 序列化
- `tantivy` - 全文搜索
- `zstd` - 压缩

#### claudemem-context

**职责**: 上下文构建和 token 管理

**主要功能**:
- 上下文构建器
- Token 计数和预算
- 内容聚合和格式化

**关键文件**:
- `src/builder.rs` - 上下文构建
- `src/tokenizer.rs` - Token 计数

**依赖**:
- `tiktoken-rs` - Token 化
- `claudemem-core` - 核心类型

#### claudemem-store

**职责**: 存储抽象层

**主要功能**:
- `MemStore` trait
- 存储配置和选项
- 高级存储操作

**关键文件**:
- `src/lib.rs` - 存储接口
- `src/config.rs` - 配置

**依赖**:
- `claudemem-core` - 存储实现

#### claudemem-api

**职责**: HTTP REST API 服务器

**主要功能**:
- RESTful API 端点
- JSON 请求/响应处理
- CORS 和日志中间件

**关键文件**:
- `src/main.rs` - 服务器入口
- `src/handlers.rs` - 请求处理器
- `src/server.rs` - Axum 服务器配置

**依赖**:
- `axum` - Web 框架
- `tokio` - 运行时
- `tower-http` - 中间件

#### claudemem-cli

**职责**: 命令行工具

**主要功能**:
- Store 初始化
- Memory 和 Observation CRUD
- 查询和搜索
- Timeline 查看

**关键文件**:
- `src/main.rs` - CLI 入口
- `src/commands/` - 命令实现

**依赖**:
- `clap` - CLI 解析
- `claudemem-store` - 存储操作

#### claudemem-daemon

**职责**: 后台守护进程

**主要功能**:
- 长期运行的服务
- 配置文件管理
- 日志轮转
- 信号处理

**关键文件**:
- `src/main.rs` - 守护进程入口
- `src/config.rs` - 配置加载

**依赖**:
- `claudemem-api` - API 服务器
- `tracing` - 日志

#### claudemem-mcp

**职责**: Model Context Protocol 服务器

**主要功能**:
- JSON-RPC 2.0 处理
- Tools/Resources/Prompts API
- stdio 通信

**关键文件**:
- `src/main.rs` - MCP 服务器
- `src/server.rs` - 协议处理
- `src/tools.rs` - 工具实现

**依赖**:
- `tokio` - stdio 处理
- `claudemem-store` - 数据访问

#### claudemem-plugin

**职责**: Claude Code 插件集成

**主要功能**:
- Hook 命令实现
- Session 管理
- 与 Claude Code 集成

**关键文件**:
- `src/main.rs` - CLI 入口
- `src/commands/` - Hook 命令

**依赖**:
- `claudemem-store` - 存储访问
- `claudemem-api` - HTTP 客户端

### 依赖管理

项目使用 workspace 依赖来确保版本一致性：

```toml
[workspace.dependencies]
tokio = { version = "1.40", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
# ... 更多依赖
```

在各个 crate 中使用：

```toml
[dependencies]
tokio = { workspace = true }
serde = { workspace = true }
```

这样可以确保所有 crate 使用相同版本的依赖。

---

## 构建和测试

### 本地构建

**开发构建**（快速编译，较少优化）:

```bash
cargo build
```

**发布构建**（完全优化）:

```bash
cargo build --release
```

**特定 crate 构建**:

```bash
cargo build -p claudemem-core
cargo build -p claudemem-api
```

### 运行测试

**运行所有测试**:

```bash
cargo test
```

**运行特定 crate 的测试**:

```bash
cargo test -p claudemem-core
```

**运行特定测试**:

```bash
cargo test test_store_memory
```

**显示测试输出**:

```bash
cargo test -- --nocapture
```

**并行运行测试**:

```bash
cargo test -- --test-threads=4
```

### 测试覆盖率

安装 tarpaulin：

```bash
cargo install cargo-tarpaulin
```

生成覆盖率报告：

```bash
cargo tarpaulin --out Html
```

报告将生成在 `tarpaulin-report.html`。

### CI/CD

项目使用 GitHub Actions 进行持续集成：

**CI 工作流** (`.github/workflows/ci.yml`):
- 格式检查 (`cargo fmt`)
- Clippy linting
- 构建测试
- 单元测试

**测试工作流** (`.github/workflows/test.yml`):
- 多平台测试（macOS/Linux/Windows）
- 性能基准测试
- 文档测试

**发布工作流** (`.github/workflows/release.yml`):
- 多平台二进制构建
- 自动创建 GitHub Release
- 生成校验和

本地验证 CI：

```bash
# 格式检查
cargo fmt --all -- --check

# Clippy
cargo clippy --all-targets --all-features -- -D warnings

# 完整测试
cargo test --all-features
```

### 性能基准测试

项目使用 Criterion.rs 进行基准测试：

```bash
# 运行所有基准
cargo bench

# 运行特定基准
cargo bench --bench write_performance

# 生成 HTML 报告
cargo bench -- --save-baseline main
```

基准报告生成在 `target/criterion/` 目录。

---

## 代码风格

### 格式化

项目使用 `rustfmt` 进行代码格式化：

```bash
# 格式化所有代码
cargo fmt

# 检查格式
cargo fmt --all -- --check
```

**格式化规则**:
- 最大行宽: 100 字符
- 使用 4 空格缩进
- 链式调用优先缩进

### Linting

项目使用 `clippy` 进行代码检查：

```bash
# 运行 clippy
cargo clippy --all-targets --all-features

# 严格模式（CI 使用）
cargo clippy --all-targets --all-features -- -D warnings
```

**常见 Clippy 警告**:
- `unused_imports` - 未使用的导入
- `dead_code` - 未使用的代码
- `unwrap_used` - 应该处理错误
- `expect_used` - 应该处理错误

### 代码规范

#### 命名约定

**类型**: `PascalCase`

```rust
pub struct MemoryStore { }
pub enum ErrorType { }
```

**函数和方法**: `snake_case`

```rust
pub fn store_memory(&self) -> Result<()> { }
pub fn get_timeline(&self) -> Vec<Observation> { }
```

**常量**: `SCREAMING_SNAKE_CASE`

```rust
pub const MAX_MEMORY_SIZE: usize = 1024;
```

**模块**: `snake_case`

```
src/storage/mod.rs
src/api/handlers.rs
```

#### 错误处理

使用 `thiserror` 定义错误类型：

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum StoreError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Memory not found: {0}")]
    MemoryNotFound(String),
}
```

使用 `Result` 传播错误：

```rust
pub fn store_memory(&mut self, memory: Memory) -> Result<(), StoreError> {
    self.write_to_wal(&memory)?;
    self.update_index(&memory)?;
    Ok(())
}
```

#### 文档注释

使用 `///` 进行文档注释：

```rust
/// Stores a memory in the WAL.
///
/// # Arguments
///
/// * `memory` - The memory to store
///
/// # Returns
///
/// Returns `Ok(())` if successful, or an error if storage fails.
///
/// # Examples
///
/// ```no_run
/// use claudemem_core::Memory;
///
/// let memory = Memory::new("content".to_string());
/// store.store_memory(memory)?;
/// ```
pub fn store_memory(&mut self, memory: Memory) -> Result<(), StoreError> {
    // ...
}
```

#### 测试规范

单元测试放在同一文件的 `tests` 模块：

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_store_memory() {
        let mut store = MemStore::new();
        let memory = Memory::new("test".to_string());
        assert!(store.store_memory(memory).is_ok());
    }
}
```

集成测试放在 `tests/` 目录：

```
tests/
├── integration_test.rs
└── common/
    └── mod.rs
```

---

## 贡献流程

我们欢迎所有形式的贡献！请遵循以下流程。

### 1. Fork 和 Clone

```bash
# Fork 项目到您的 GitHub 账户
# 然后克隆您的 fork
git clone https://github.com/yourusername/claudemem-rust.git
cd claudemem-rust
```

### 2. 创建分支

为您的更改创建一个描述性分支：

```bash
git checkout -b feature/your-feature-name
# 或
git checkout -b fix/bug-description
```

### 3. 进行更改

- 编写代码
- 添加测试
- 更新文档
- 运行格式化和 linting

```bash
# 格式化代码
cargo fmt

# 运行 clippy
cargo clippy --all-targets --all-features -- -D warnings

# 运行测试
cargo test --all-features
```

### 4. 提交更改

使用清晰的提交消息：

```bash
git add .
git commit -m "feat: add batch memory storage support"
```

**提交消息格式**:
- `feat:` - 新功能
- `fix:` - Bug 修复
- `docs:` - 文档更新
- `style:` - 代码风格（不影响功能）
- `refactor:` - 重构
- `test:` - 添加测试
- `chore:` - 构建/工具更改

### 5. 推送和创建 Pull Request

```bash
git push origin feature/your-feature-name
```

然后在 GitHub 上创建 Pull Request。

### Pull Request 检查清单

在提交 PR 之前，请确保：

- [ ] 代码通过 `cargo fmt --check`
- [ ] 代码通过 `cargo clippy`
- [ ] 所有测试通过 `cargo test`
- [ ] 添加了必要的测试
- [ ] 更新了相关文档
- [ ] PR 描述清晰说明了更改内容

### 代码审查

所有 PR 需要通过代码审查：

1. **自动检查**: CI 必须通过
2. **人工审查**: 至少一个维护者批准
3. **测试覆盖**: 新功能必须有测试
4. **文档**: 公共 API 必须有文档

### 发布流程

发布由维护者处理：

1. 更新 `Cargo.toml` 中的版本
2. 更新 `CHANGELOG.md`
3. 创建 git tag: `git tag v0.x.0`
4. 推送 tag: `git push origin v0.x.0`
5. GitHub Actions 自动构建和发布

---

## 调试技巧

### 日志

项目使用 `tracing` 进行日志记录：

**启用日志**:

```bash
RUST_LOG=debug cargo run
RUST_LOG=claudemem_core=trace cargo run
```

**日志级别**:
- `trace` - 最详细
- `debug` - 调试信息
- `info` - 一般信息（默认）
- `warn` - 警告
- `error` - 错误

**代码中使用**:

```rust
use tracing::{info, debug, error, instrument};

#[instrument]
pub fn store_memory(&mut self, memory: Memory) -> Result<(), StoreError> {
    debug!(content = %memory.content, "Storing memory");
    // ...
    info!("Memory stored successfully");
    Ok(())
}
```

### 调试构建

使用调试符号构建：

```bash
cargo build
# 或
cargo build --profile dev
```

### 使用 LLDB/GDB

**macOS (LLDB)**:

```bash
lldb target/debug/claudemem
(lldb) breakpoint set --name store_memory
(lldb) run
(lldb) step
(lldb) print variable_name
```

**Linux (GDB)**:

```bash
gdb target/debug/claudemem
(gdb) break store_memory
(gdb) run
(gdb) step
(gdb) print variable_name
```

### VS Code 调试

创建 `.vscode/launch.json`：

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "type": "lldb",
      "request": "launch",
      "name": "Debug claudemem",
      "cargo": {
        "args": ["build", "--package=claudemem-cli"],
        "filter": {
          "name": "claudemem",
          "kind": "bin"
        }
      },
      "args": [],
      "cwd": "${workspaceFolder}"
    }
  ]
}
```

### 性能分析

**使用 flamegraph**:

```bash
cargo install flamegraph
cargo flamegraph --bin claudemem
```

**使用 perf (Linux)**:

```bash
perf record -g target/release/claudemem
perf report
```

**内存分析**:

使用 `valgrind`:

```bash
valgrind --leak-check=full target/release/claudemem
```

或使用 `heaptrack`:

```bash
heaptrack target/release/claudemem
heaptrack_print heaptrack.$pid.*
```

### 常见问题排查

#### 编译错误

**依赖冲突**:
```bash
cargo update
cargo clean
cargo build
```

**缓存问题**:
```bash
cargo clean
cargo build
```

#### 测试失败

**单个测试调试**:
```bash
cargo test test_name -- --nocapture -- --exact
```

**查看标准输出**:
```bash
cargo test -- --nocapture
```

#### 性能问题

**使用 Criterion 基准**:
```bash
cargo bench
```

**分析热点**:
```bash
cargo flamegraph
```

---

## 扩展开发

### 开发插件

ClaudeMem 支持通过 hooks 扩展功能。

**Hook 位置**: `.claude-plugin/hooks/`

**可用的 hooks**:
- `setup` - 初始化
- `session-start` - 会话开始
- `post-tool-use` - 工具使用后
- `stop` - 停止

**Hook 实现示例**:

```bash
#!/bin/bash
# .claude-plugin/hooks/session-start

# 读取 JSON 输入
SESSION_ID=$(jq -r '.session_id')

# 调用插件命令
claudemem-plugin start --session-id "$SESSION_ID"
```

### 自定义索引

扩展搜索功能：

```rust
use tantivy::{schema::*, Index, Doc};

// 自定义 schema
let schema = Schema::builder()
    .add_text_field("content", TEXT | STORED)
    .add_text_field("tags", TEXT)
    .build();

// 创建索引
let index = Index::create_in_dir(&path, schema.clone)?;
let mut index_writer = index.writer(50_000_000)?;

// 添加文档
let content = schema.get_field("content").unwrap();
index_writer.add_document(doc!(content => "my content"))?;
```

### 添加新的 MCP 工具

在 `claudemem-mcp/src/tools.rs` 中添加：

```rust
pub(crate) fn handle_my_custom_tool(
    params: Value,
    store: &MemStore,
) -> Result<Value, Error> {
    // 解析参数
    let param1 = params["arg1"].as_str().ok_or(Error::MissingArg)?;

    // 执行逻辑
    let result = store.do_something(param1)?;

    // 返回结果
    Ok(json!({
        "result": result
    }))
}

// 在工具注册中添加
pub(crate) fn register_tools() -> Vec<Tool> {
    vec![
        // ... 现有工具
        Tool {
            name: "my_custom_tool".to_string(),
            description: "My custom tool".to_string(),
            input_schema: json!({
                "type": "object",
                "properties": {
                    "arg1": {"type": "string"}
                }
            }),
        },
    ]
}
```

### 添加新的 CLI 命令

在 `claudemem-cli/src/commands/` 中添加：

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
pub struct MyCommand {
    /// 命令参数
    pub arg: String,
}

pub fn run(cmd: MyCommand, store_path: &Path) -> Result<(), Box<dyn Error>> {
    let store = MemStore::open(store_path)?;

    // 命令逻辑
    println!("Running with arg: {}", cmd.arg);

    Ok(())
}

// 在 main.rs 中注册
#[derive(Subcommand)]
enum Commands {
    // ... 现有命令
    MyCommand(MyCommand),
}
```

### 自定义存储后端

实现 `MemStore` trait：

```rust
use claudemem_store::{MemStore, Result as StoreResult};

pub struct MyCustomStore {
    // 自定义字段
}

impl MemStore for MyCustomStore {
    fn store_memory(&mut self, memory: Memory) -> StoreResult<()> {
        // 自定义存储逻辑
        Ok(())
    }

    fn get_memory(&self, id: &str) -> StoreResult<Option<Memory>> {
        // 自定义检索逻辑
        Ok(None)
    }

    // ... 实现所有必要的方法
}
```

---

## 获取帮助

如果您在开发过程中遇到问题：

- **查看文档**: `docs/zh/` 目录
- **搜索 Issues**: GitHub Issues
- **提问题**: 创建新的 GitHub Issue
- **讨论**: GitHub Discussions

---

## 相关文档

- [安装指南](./01-installation.md)
- [快速开始](./02-quickstart.md)
- [架构说明](./03-architecture.md)
- [CLI 命令参考](./04-cli-reference.md)
- [API 参考](./05-api-reference.md)
- [MCP 集成指南](./06-mcp-integration.md)
- [故障排查](./10-troubleshooting.md)

---

感谢您对 ClaudeMem 项目的贡献！🎉
