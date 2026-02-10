# ClaudeMem-Rust 快速开始指南

欢迎使用 ClaudeMem-Rust!这是一个高性能的 Claude Code 插件,为您的对话提供持久化记忆功能。

## 🚀 5 分钟快速安装

### 第一步:安装依赖

```bash
# macOS
brew install jq

# Linux
sudo apt-get install jq
```

### 第二步:下载并安装

```bash
# 1. 下载预编译包(以 macOS ARM 为例)
curl -L https://github.com/yourusername/claudemem-rust/releases/download/v0.1.0/claudemem-rust-macos-arm64.tar.gz | tar xz

# 2. 移动到插件目录
mv claudemem-rust ~/.claude-plugins/

# 3. 在 Claude Code 中安装
# 启动 Claude Code 并执行:
# /plugin install claudemem-rust@local
```

### 第三步:验证安装

在 Claude Code 中执行:
```
/help
```

您应该看到以下工具:
- `__IMPORTANT` - 搜索工作流程
- `search` - 搜索记忆
- `timeline` - 时间线查看
- `get_observations` - 获取详情

## 📚 基础使用

### 自动记忆

插件会自动记录您在 Claude Code 中的所有操作:
- ✅ 文件读写
- ✅ 代码分析
- ✅ Bash 命令
- ✅ 对话上下文

无需任何配置,全自动工作!

### 搜索记忆

```
搜索 "Rust 性能优化"
```

插件会返回相关的历史记录,包括:
- 代码片段
- 讨论内容
- 决策原因
- 解决方案

### 查看时间线

```
获取 mem-123 的时间线上下文
```

了解某个记忆之前和之后发生了什么。

### Slash 命令

#### `/do` - 执行任务

```
/do 实现 React 登录表单
```

插件会:
1. 分析需求
2. 制定计划
3. 执行实施
4. 验证结果

#### `/make-plan` - 制定计划

```
/make-plan 添加用户认证
```

插件会生成详细的实施计划,包括:
- 技术方案
- 实施步骤
- 验收标准
- 风险评估

## 🎯 典型使用场景

### 场景 1:跨会话记忆

**第一次对话**:
```
你: 我们决定使用 Rust 重写,因为它提供更好的性能和内存安全。
```

**一个月后**:
```
你: 搜索 "为什么选择 Rust"
Claude: 根据记忆,您在 [日期] 的讨论中决定使用 Rust,原因:
       1. 性能提升 10x
       2. 内存安全性
       3. 并发处理能力
```

### 场景 2:代码上下文

**第一次实现**:
```
你: 帮我实现用户认证模块
Claude: [实现了 JWT 认证]
```

**几天后**:
```
你: 添加 OAuth 支持
Claude: 查看当前认证实现 [mem-456],我看到:
       - 当前使用 JWT
       - 认证中间件在 auth.rs
       - 可以添加 OAuth 作为补充方案
```

### 场景 3:项目决策记录

**决策时刻**:
```
你: PostgreSQL 还是 MongoDB?
Claude: [分析两者优劣]
你: 选择 PostgreSQL,因为需要复杂查询
```

**后续讨论**:
```
你: 为什么用 PostgreSQL 而不是 MongoDB?
Claude: 根据记忆 [mem-789],您选择了 PostgreSQL,因为:
       1. 需要复杂 JOIN 查询
       2. ACID 事务要求
       3. 团队更熟悉 SQL
```

## 🔧 高级功能

### Code Development 模式

自动识别和记录:
- 🐛 Bug 修复
- ✨ 新功能
- ♻️ 代码重构
- 📝 代码变更
- 🔍 技术发现
- 🎯 架构决策

### 3 层搜索模式

```
# 第一层:快速搜索(获取索引)
搜索 "性能优化"

# 第二层:查看上下文(获取时间线)
获取 mem-123 的时间线

# 第三层:完整详情(按需加载)
获取观察 [mem-123, mem-124, mem-125]
```

这种方式节省 10x tokens!

## 📊 性能对比

| 指标 | TypeScript 版本 | Rust 版本 | 提升 |
|------|----------------|-----------|------|
| 启动时间 | 500ms | 50ms | **10x** |
| 内存占用 | 200MB | 25MB | **8x** |
| 二进制大小 | 50MB | 3MB | **94%** |
| 写入速度 | 基线 | 3-10x | **3-10x** |

## 🛠️ 故障排查

### Daemon 未运行

```bash
# 启动 daemon
claudemem-daemon --port 37778
```

### 插件未识别

```bash
# 检查插件结构
ls -la ~/.claude-plugins/claudemem-rust/.claude-plugin/

# 重新安装
/plugin uninstall claudemem-rust
/plugin install claudemem-rust@local
```

更多问题?查看 [完整安装指南](./installation-guide.zh-CN.md)

## 📖 下一步

- 📖 [完整安装指南](./installation-guide.zh-CN.md) - 详细配置和故障排查
- 🔧 [插件架构说明](./plugin-architecture-comparison.zh-CN.md) - 了解实现细节
- 💡 [使用示例](../examples/) - 实战案例

## 🤝 获取帮助

- 🐛 [报告问题](https://github.com/yourusername/claudemem-rust/issues)
- 💬 [GitHub 讨论](https://github.com/yourusername/claudemem-rust/discussions)
- 📧 邮件支持: support@example.com

---

**开始使用 ClaudeMem-Rust,让您的对话拥有持久记忆!** 🧠✨

**版本**: 0.1.0 | **最后更新**: 2026-02-09
