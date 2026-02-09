# ClaudeMem-Rust 快速参考卡

## 🚀 快速安装(3 步)

```bash
# 1. 下载预编译包
curl -L https://github.com/xxx/claudemem-rust/releases/download/v0.1.0/claudemem-rust-macos-arm64.tar.gz | tar xz

# 2. 移动到插件目录
mv claudemem-rust ~/.claude-plugins/

# 3. 在 Claude Code 中安装
/plugin install claudemem-rust@local
```

## 🔍 常用命令

### 在 Claude Code 中

```
# 搜索记忆
搜索 "Rust 性能优化"

# 查看时间线
获取 mem-123 的时间线上下文

# 获取详情
获取观察 [mem-123, mem-124]

# 使用 slash 命令
/do 实现 React 登录表单
/make-plan 添加用户认证
```

### 在命令行中

```bash
# 启动 daemon
claudemem-daemon --port 37778

# 查看记忆
claudemem-plugin query "Rust" --limit 10

# 查看 timeline
claudemem-plugin timeline --session-id abc123

# 生成摘要
claudemem-plugin summarize --session-id abc123
```

## 📁 目录结构

```
~/.claude-mem/
├── store.cmem          # 存储文件
├── config.toml         # 配置文件(可选)
├── daemon.log          # Daemon 日志
└── error.log           # 错误日志

~/.claude-plugins/claudemem-rust/
└── .claude-plugin/
    ├── bin/            # 二进制文件
    ├── scripts/        # Hook 脚本
    ├── commands/       # Slash 命令
    ├── modes/          # 行为模式
    └── ui/             # Web UI
```

## 🛠️ 故障排查

### Daemon 未运行

```bash
# 检查端口
lsof -i :37778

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

### 查看日志

```bash
# Daemon 日志
tail -f ~/.claude-mem/daemon.log

# 错误日志
cat ~/.claude-mem/error.log
```

## 📊 性能对比

| 指标 | TypeScript | Rust | 提升 |
|------|-----------|------|------|
| 启动 | 500ms | 50ms | **10x** |
| 内存 | 200MB | 25MB | **8x** |
| 大小 | 50MB | 5MB | **90%** |

## 🎯 3 层搜索模式

```
1. search(query)          → 快速搜索,获取索引
2. timeline(anchor=ID)    → 查看上下文
3. get_observations([ID]) → 获取完整详情
```

**节省 10x tokens!**

## 🔧 环境变量

```bash
export CLAUDEMEM_STORE=~/.claude-mem/store.cmem
export CLAUDEMEM_PORT=37778
export RUST_LOG=info  # 或 debug
```

## 📚 更多文档

- 📖 [完整安装指南](./installation-guide.zh-CN.md)
- ⚡ [快速开始](./quick-start.zh-CN.md)
- 📊 [实施总结](./implementation-summary.zh-CN.md)
- 📋 [最终报告](./final-report.zh-CN.md)

## 🆘 获取帮助

- 🐛 [报告问题](https://github.com/xxx/claudemem-rust/issues)
- 💬 [GitHub 讨论](https://github.com/xxx/claudemem-rust/discussions)
- 📧 邮件: support@example.com

---

**版本**: 0.1.0 | **更新**: 2026-02-09
