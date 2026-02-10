# ClaudeMem 术语对照表

**版本**: v1.0
**最后更新**: 2026-02-10

---

## 核心概念

| 英文 | 中文 | 定义 |
|------|------|------|
| **Memory** | 记忆 | 存储的基本单元，包含内容和元数据 |
| **Observation** | 观察 | 附加到记忆的结构化信息 |
| **Session** | 会话 | Claude Code 的一次对话 |
| **Store** | 存储 | 底层存储引擎，管理所有记忆数据 |
| **MCP** | Model Context Protocol | 模型上下文协议，Claude Code 的插件标准 |

---

## 架构组件

| 英文 | 中文 | 定义 |
|------|------|------|
| **MCP Server** | MCP 服务器 | 实现 MCP 协议的 HTTP 服务器 |
| **Daemon** | 守护进程 | 后台运行的服务进程 |
| **Hook** | 钩子 | 在特定事件触发的回调函数 |
| **CLI** | Command Line Interface | 命令行界面 |
| **WAL** | Write-Ahead Log | 预写日志，用于崩溃恢复 |

---

## 存储相关

| 英文 | 中文 | 定义 |
|------|------|------|
| **.cmem format** | .cmem 格式 | ClaudeMem 的专有二进制存储格式 |
| **Data Segment** | 数据段 | 存储实际记忆数据的区域 |
| **Index Segment** | 索引段 | 存储搜索索引的区域 |
| **Hybrid Search** | 混合搜索 | 结合关键词、语义和时间的搜索 |
| **RRF** | Reciprocal Rank Fusion | 倒数排名融合，用于合并多个搜索结果 |

---

## 搜索相关

| 英文 | 中文 | 定义 |
|------|------|------|
| **Semantic Search** | 语义搜索 | 基于向量相似度的搜索 |
| **Keyword Search** | 关键词搜索 | 基于词匹配的搜索 |
| **Temporal Search** | 时间搜索 | 基于时间范围的搜索 |
| **HNSW** | Hierarchical Navigable Small World | 用于向量索引的图算法 |
| **Tantivy** | - | Rust 全文搜索引擎库 |

---

## Claude Code 集成

| 英文 | 中文 | 定义 |
|------|------|------|
| **Plugin** | 插件 | 扩展 Claude Code 功能的模块 |
| **Tool** | 工具 | Claude 可以调用的函数（MCP 概念） |
| **Resource** | 资源 | Claude 可以访问的数据（MCP 概念） |
| **Prompt** | 提示模板 | 预定义的提示词（MCP 概念） |
| **Slash Command** | 斜杠命令 | 以 `/` 开头的用户命令 |

---

## Hook 类型

| 英文 | 中文 | 触发时机 |
|------|------|----------|
| **Setup Hook** | 安装钩子 | 插件首次安装时 |
| **SessionStart Hook** | 会话开始钩子 | Claude Code 会话开始时 |
| **PostToolUse Hook** | 工具使用后钩子 | Claude 调用工具后 |
| **Stop Hook** | 停止钩子 | Claude Code 关闭时 |

---

## 性能指标

| 英文 | 中文 | 定义 |
|------|------|------|
| **Startup Time** | 启动时间 | 程序从启动到可用的时间 |
| **Memory Footprint** | 内存占用 | 程序运行时使用的内存量 |
| **Latency** | 延迟 | 操作的响应时间 |
| **Throughput** | 吞吐量 | 单位时间处理的请求数 |
| **p50/p95/p99** | - | 延迟的 50/95/99 百分位数 |

---

## 数据结构

| 英文 | 中文 | 定义 |
|------|------|------|
| **MemoryID** | 记忆 ID | 记忆的唯一标识符 |
| **MemoryType** | 记忆类型 | 记忆的分类（如 observation, summary） |
| **Tags** | 标签 | 用于分类和检索的关键词 |
| **Timestamp** | 时间戳 | 记录创建或修改的时间 |
| **Metadata** | 元数据 | 描述数据的数据 |

---

## 开发相关

| 英文 | 中文 | 定义 |
|------|------|------|
| **Crate** | - | Rust 的包单位 |
| **Workspace** | 工作空间 | 多个相关 crates 的集合 |
| **Trait** | 特征 | Rust 的接口抽象 |
| **Lifetime** | 生命周期 | Rust 的内存管理概念 |
| **Borrow Checker** | 借用检查器 | Rust 的编译时内存安全检查 |

---

## 测试相关

| 英文 | 中文 | 定义 |
|------|------|------|
| **Unit Test** | 单元测试 | 测试单个函数或模块 |
| **Integration Test** | 集成测试 | 测试多个组件的交互 |
| **End-to-End Test** | 端到端测试 | 测试完整的用户流程 |
| **Benchmark** | 基准测试 | 性能测试 |
| **Criterion** | - | Rust 的基准测试框架 |

---

## 配置相关

| 英文 | 中文 | 定义 |
|------|------|------|
| **Config File** | 配置文件 | 存储配置信息的文件 |
| **Environment Variable** | 环境变量 | 操作系统级别的配置 |
| **YAML/TOML** | - | 配置文件格式 |
| **Default Value** | 默认值 | 配置项的预设值 |

---

## 错误和异常

| 英文 | 中文 | 定义 |
|------|------|------|
| **Error Handling** | 错误处理 | 程序对错误情况的响应 |
| **Result Type** | Result 类型 | Rust 的错误处理类型 |
| **Option Type** | Option 类型 | Rust 的可选值类型 |
| **Panic** | 恐慌 | Rust 的不可恢复错误 |
| ** unwrap()** | - | 强制获取值的函数（可能 panic） |

---

## 文档相关

| 英文 | 中文 | 定义 |
|------|------|------|
| **README** | - | 项目说明文件 |
| **API Reference** | API 参考 | 应用程序接口文档 |
| **Quick Start** | 快速开始 | 快速上手指南 |
| **Troubleshooting** | 故障排查 | 问题解决方案文档 |
| **FAQ** | Frequently Asked Questions | 常见问题解答 |

---

## 缩写词

| 缩写 | 全称 | 中文 |
|------|------|------|
| **MCP** | Model Context Protocol | 模型上下文协议 |
| **CLI** | Command Line Interface | 命令行界面 |
| **WAL** | Write-Ahead Log | 预写日志 |
| **RRF** | Reciprocal Rank Fusion | 倒数排名融合 |
| **HNSW** | Hierarchical Navigable Small World | 分层导航小世界图 |
| **JSON** | JavaScript Object Notation | JSON 数据格式 |
| **RPC** | Remote Procedure Call | 远程过程调用 |
| **FFI** | Foreign Function Interface | 外部函数接口 |
| **API** | Application Programming Interface | 应用程序接口 |
| **ID** | Identifier | 标识符 |

---

## 技术栈

| 技术 | 用途 | 版本要求 |
|------|------|----------|
| **Rust** | 编程语言 | 1.70+ |
| **Tokio** | 异步运行时 | 1.35+ |
| **Tantivy** | 全文搜索 | 0.25+ |
| **Serde** | 序列化/反序列化 | 1.0+ |
| **Bincode** | 二进制序列化 | 1.3+ |
| **Chrono** | 时间处理 | 0.4+ |

---

## 常见命令

| 命令 | 用途 | 示例 |
|------|------|------|
| `claudemem-mcp` | 启动 MCP 服务器 | `claudemem-mcp --store ./store.cmem` |
| `cargo build` | 构建项目 | `cargo build --release` |
| `cargo test` | 运行测试 | `cargo test --all` |
| `cargo run` | 运行程序 | `cargo run --bin claudemem-mcp` |

---

## 文件路径

| 路径 | 说明 |
|------|------|
| `~/.claude-mem/store.cmem` | 默认存储文件位置 |
| `~/.claude-mem/store.cmem.wal` | WAL 文件位置 |
| `~/.config/Claude/claude_desktop_config.json` | Linux Claude Code 配置 |
| `~/Library/Application Support/Claude/claude_desktop_config.json` | macOS Claude Code 配置 |
| `%APPDATA%\Claude\claude_desktop_config.json` | Windows Claude Code 配置 |

---

## 版本控制

| 术语 | 说明 |
|------|------|
| **v0.1.0** | 初始发布版本 |
| **Semantic Versioning** | 语义化版本控制（主版本.次版本.修订号） |
| **Release** | 发布版本 |
| **Beta** | 测试版本 |
| **Alpha** | 内测版本 |

---

## 贡献

| 英文 | 中文 |
|------|------|
| **Pull Request** | 拉取请求 |
| **Issue** | 问题 |
| **Commit** | 提交 |
| **Branch** | 分支 |
| **Merge** | 合并 |

---

## 使用说明

### 术语使用规范

1. **优先使用中文**：在中文文档中，优先使用中文术语
2. **英文首次出现时标注**：例如 "MCP (Model Context Protocol)"
3. **技术术语保留英文**：如 API、CLI、JSON 等通用缩写
4. **保持一致性**：同一概念在所有文档中使用相同翻译

### 特殊情况

- **专有名词**：如 Rust、Tokio、Tantivy 保持原文
- **命令和代码**：使用英文原文
- **配置项名称**：使用英文原文
- **文件名和路径**：使用英文原文

---

## 更新日志

| 日期 | 版本 | 更新内容 |
|------|------|----------|
| 2026-02-10 | v1.0 | 初始版本 |

---

**建议**: 如果发现术语不一致或有新的术语需要添加，请提交 Issue 或 Pull Request。
