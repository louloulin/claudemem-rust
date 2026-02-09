# ClaudeMem 快速开始

在 5 分钟内快速上手 ClaudeMem，体验强大的 AI 记忆系统。

## 📋 前置条件

在开始之前，请确保您已经：

✅ **完成了 ClaudeMem 的安装**

如果您还未安装，请先阅读 [安装指南](./01-installation.md) 完成安装。

---

## 🚀 5 分钟快速体验

### 第一步：启动 ClaudeMem 守护进程

ClaudeMem 需要一个后台守护进程来管理数据存储和检索。

```bash
# 创建数据目录
mkdir -p ~/.claudemem

# 启动守护进程
claudemem-daemon start --store-path ~/.claudemem/store.cmem

# 验证守护进程运行状态
claudemem-daemon status
```

**预期输出**：
```
✅ ClaudeMem 守护进程运行中
PID: 12345
Store: /Users/yourname/.claudemem/store.cmem
API: http://localhost:37777
```

<details>
<summary><strong>❓ 遇到问题？</strong></summary>

**问题**：`command not found: claudemem-daemon`

**解决方案**：确保您已完成安装并配置了 PATH。参考 [安装指南 - 验证安装](./01-installation.md#验证安装)

**问题**：`Address already in use`

**解决方案**：端口 37777 已被占用，可以指定其他端口：
```bash
claudemem-daemon start --port 37778 --store-path ~/.claudemem/store.cmem
```
</details>

---

### 第二步：存储您的第一条记忆

现在守护进程已启动，让我们通过 Claude Code 存储第一条记忆。

**在 Claude Code 中输入**：

```
记住：今天我开始使用 ClaudeMem，这是一个强大的 AI 记忆系统
```

**Claude 的响应**：

```
✅ 已成功存储记忆！

记忆内容：今天我开始使用 ClaudeMem，这是一个强大的 AI 记忆系统
记忆 ID: mem-20260209-120000-abc1
时间戳: 2026-02-09 12:00:00 UTC
标签: []
```

恭喜！您已经成功存储了第一条记忆。

---

### 第三步：搜索您的记忆

让我们测试搜索功能，验证记忆能够被正确检索。

**在 Claude Code 中输入**：

```
我刚才让你记住的是什么？
```

**Claude 的响应**：

```
🔍 搜索结果：

找到 1 条相关记忆：

今天我开始使用 ClaudeMem，这是一个强大的 AI 记忆系统

相关性: 0.95
```

太棒了！搜索功能正常工作。

---

### 第四步：查看时间线

让我们查看按时间顺序排列的所有记忆。

**在 Claude Code 中输入**：

```
按时间顺序显示我最近的记忆
```

**Claude 的响应**：

```
📅 记忆时间线：

2026-02-09 12:00:00 - 今天我开始使用 ClaudeMem，这是一个强大的 AI 记忆系统

总计: 1 条记忆
```

---

### 第五步：获取智能摘要

ClaudeMem 可以使用 AI 为您的记忆生成智能摘要。

**在 Claude Code 中输入**：

```
使用 summarize 模板为我的记忆生成摘要
```

**Claude 的响应**：

```
📝 智能摘要：

您当前有 1 条记忆。

核心内容：
- 开始使用 ClaudeMem AI 记忆系统

关键发现：
- 这是一个新的工具学习和探索阶段
```

---

## 🎯 实际使用场景

### 场景一：记录编程决策

```
你: 记住：在这个项目中我们选择了 Rust 而不是 C++，因为内存安全性和并发支持更好
Claude: ✅ 已存储记忆："在这个项目中我们选择了 Rust 而不是 C++，因为内存安全性和并发支持更好"

[几天后]

你: 我们为什么选择 Rust 而不是 C++？
Claude: 根据您的记忆，选择 Rust 而不是 C++ 的原因是：内存安全性和并发支持更好
```

### 场景二：跟踪 Bug 修复

```
你: 记住：修复了 API 响应慢的问题，原因是数据库查询缺少索引，解决方案是在 user_id 字段添加索引
Claude: ✅ 已存储记忆："修复了 API 响应慢的问题..."

[一周后]

你: 之前那个 API 慢的问题是怎么解决的？
Claude: 根据记忆记录，API 响应慢的问题通过在 user_id 字段添加索引得到解决
```

### 场景三：学习笔记

```
你: 记住：学习了 Rust 的所有权系统 - 值在任一时刻只能有一个所有者，离开作用域时自动释放
Claude: ✅ 已存储记忆："学习了 Rust 的所有权系统..."

[需要复习时]

你: 帮我复习 Rust 的所有权概念
Claude: 根据您的学习笔记：Rust 的所有权系统规定值在任一时刻只能有一个所有者，离开作用域时自动释放
```

---

## 🔧 高级功能快速预览

### 1. 访问所有会话

```
显示所有会话列表
```

ClaudeMem 会显示您与 Claude 的所有历史会话，包括每个会话的记忆数量。

### 2. 使用 Prompt 模板

ClaudeMem 提供了多个预定义的 Prompt 模板：

- **`summarize`** - 生成智能摘要
- **`search-help`** - 搜索辅助和优化建议
- **`session-context`** - 获取会话上下文
- **`code-analysis`** - 代码分析

```
使用 code-analysis 模板分析当前代码库
```

### 3. 查看观察记录

```
显示最近的观察记录
```

观察记录是 ClaudeMem 自动捕获的详细事件日志，包括工具使用、消息等。

---

## 📊 可用的 MCP 工具

当 ClaudeMem 正常连接时，Claude Code 可以访问以下工具：

| 工具 | 用途 | 示例 |
|------|------|------|
| `__IMPORTANT` | 查看 3 层模式文档 | "查看 ClaudeMem 的使用模式" |
| `search` | 搜索记忆 | "搜索关于 Rust 的记忆" |
| `timeline` | 查看时间线 | "显示最近的记忆时间线" |
| `get_observations` | 获取观察记录 | "显示最近 10 条观察" |

### 资源访问

| 资源 | URI | 用途 |
|------|-----|------|
| 会话列表 | `sessions:///` | 浏览所有会话 |
| 摘要列表 | `summaries:///` | 浏览 AI 生成的摘要 |

---

## 💡 使用技巧

### 1. 结构化记忆

让记忆更容易被搜索到：

```
❌ 差: "记住一些配置信息"

✅ 好: "记住：数据库配置 - host=localhost, port=5432, database=myapp"
```

### 2. 使用标签

在记忆中添加关键词以便搜索：

```
记住：[配置] 使用 Rust 1.70+ 版本进行编译
记住：[API] 用户认证端点位于 /api/v1/auth
记住：[Bug] 修复了登录时的 session 泄漏问题
```

### 3. 定期总结

定期使用 `summarize` 模板总结进展：

```
使用 summarize 模板总结本周的工作进展
```

---

## 🛠️ CLI 快速参考

除了通过 Claude Code，您也可以直接使用命令行工具：

```bash
# 初始化新的存储
claudemem init --path ./my-store.cmem

# 启动 HTTP API 服务器
claudemem serve --port 37777 --store ./my-store.cmem

# 查询记忆
claudemem query "Rust" --limit 5 --store ./my-store.cmem

# 导出为 JSON
claudemem export --output backup.json --store ~/.claudemem/store.cmem

# 从 TypeScript 版本导入
claudemem import --path ~/.claude-mem/database.sqlite --store ~/.claudemem/store.cmem
```

---

## ❓ 常见问题

### Q: 我的记忆存储在哪里？

**A**: 默认位置是 `~/.claudemem/store.cmem`。这是一个单一的二进制文件，包含所有记忆、索引和元数据。

### Q: 我的记忆会被上传到云端吗？

**A**: 不会。ClaudeMem 完全在本地运行，所有数据都存储在您的计算机上。

### Q: 可以搜索中文内容吗？

**A**: 可以！ClaudeMem 支持中文全文搜索和语义搜索。

### Q: 记忆会占用多少空间？

**A**: 每条记忆通常只占用几 KB。即使是 10,000 条记忆，总大小通常也不会超过 100MB。

### Q: 如何备份数据？

**A**: 只需复制 `.cmem` 文件：
```bash
cp ~/.claudemem/store.cmem ~/backup/claudemem_$(date +%Y%m%d).cmem
```

---

## 📚 下一步

恭喜您完成了快速开始！现在您可以：

1. **深入学习** - 阅读 [架构说明](./03-architecture.md) 了解系统设计
2. **掌握 CLI** - 查看 [CLI 命令参考](./04-cli-reference.md) 学习所有命令
3. **API 集成** - 阅读 [API 参考](./05-api-reference.md) 了解编程接口
4. **故障排查** - 查看 [故障排查指南](./10-troubleshooting.md) 解决问题

---

## 🎓 推荐学习路径

```
快速开始（您在这里）
    ↓
架构说明（了解系统设计）
    ↓
CLI 命令参考（掌握命令行工具）
    ↓
API 参考（学习编程接口）
    ↓
MCP 集成指南（深入 Claude Code 集成）
```

---

**需要帮助？**

- 📖 查看 [安装指南](./01-installation.md)
- 🔧 查看 [故障排查](./10-troubleshooting.md)
- 🐛 报告问题：[GitHub Issues](https://github.com/yourusername/claudemem-rust/issues)

---

**最后更新**: 2026-02-09
**版本**: 0.1.0
