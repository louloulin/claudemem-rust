# Claude Code 插件系统

ClaudeMem Rust 实现包含完整的 Claude Code 插件系统，提供自动上下文管理、智能搜索、会话摘要等功能。

## 目录

- [系统概述](#系统概述)
- [插件结构](#插件结构)
- [Hooks 机制](#hooks-机制)
- [Slash 命令](#slash-命令)
- [自定义模式](#自定义模式)
- [安装配置](#安装配置)
- [工作原理](#工作原理)
- [扩展开发](#扩展开发)
- [故障排查](#故障排查)

## 系统概述

### 核心功能

ClaudeMem 插件系统提供以下能力：

- **自动上下文管理** - 跨会话跟踪对话历史
- **智能搜索** - 全文检索对话记录
- **工具使用跟踪** - 记录工具调用和结果
- **会话摘要** - 自动生成长对话摘要
- **性能优势** - 比 TypeScript 版本启动快 10 倍，内存节省 8 倍

### 系统架构

```
┌─────────────────┐
│   Claude Code   │
└────────┬────────┘
         │ Plugin Hooks
         ▼
┌─────────────────────────────────┐
│   .claude-plugin/               │
│   ├── plugin.json               │
│   ├── hooks/hooks.json          │
│   ├── commands/*.md             │
│   ├── modes/*.json              │
│   └── scripts/*.sh              │
└────────┬────────────────────────┘
         │ Wrapper Scripts
         ▼
┌─────────────────────────────────┐
│   claudemem-plugin CLI          │
│   ├── setup                     │
│   ├── start                     │
│   ├── observation               │
│   └── summarize                 │
└────────┬────────────────────────┘
         │ HTTP API
         ▼
┌─────────────────────────────────┐
│   claudemem-daemon              │
│   (端口: 37778)                 │
└────────┬────────────────────────┘
         │
         ▼
┌─────────────────────────────────┐
│   ~/.claude-mem/store.cmem      │
│   (持久化存储)                  │
└─────────────────────────────────┘
```

## 插件结构

### 目录组织

```
.claude-plugin/
├── plugin.json              # 插件元数据
├── CLAUDE.md               # 插件说明文档
├── INSTALL.md              # 安装指南
├── TESTING.md              # 测试指南
├── hooks/
│   └── hooks.json          # Hooks 配置
├── commands/
│   ├── do.md              # /do 命令定义
│   └── make-plan.md       # /make-plan 命令定义
├── modes/
│   └── code.json          # Code 模式定义
└── scripts/
    ├── claudemem-plugin-start.sh        # 会话启动脚本
    ├── claudemem-plugin-observation.sh  # 观察记录脚本
    └── claudemem-plugin-summarize.sh    # 会话摘要脚本
```

### 插件元数据

`plugin.json` 包含插件的基本信息：

```json
{
  "name": "claudemem-rust",
  "version": "0.1.0",
  "description": "Persistent memory system for Claude Code (Rust implementation)",
  "author": "Based on claude-mem by Alex Newman",
  "license": "AGPL-3.0",
  "repository": "https://github.com/yourusername/claudemem-rust"
}
```

## Hooks 机制

### Hook 类型

ClaudeMem 实现了 4 种 Hook 类型：

| Hook 类型 | 触发时机 | 用途 |
|-----------|----------|------|
| **Setup** | 插件安装时 | 初始化存储、创建配置 |
| **SessionStart** | 会话开始时 | 创建新会话记录 |
| **PostToolUse** | 工具调用后 | 记录工具使用和结果 |
| **Stop** | 会话结束时 | 生成会话摘要 |

### Hook 配置

`hooks/hooks.json` 定义了每种 Hook 的处理方式：

```json
{
  "description": "ClaudeMem persistent memory hooks for Claude Code",
  "hooks": {
    "Setup": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "${CLAUDE_PLUGIN_ROOT}/../../target/debug/claudemem-plugin setup",
            "timeout": 120
          }
        ]
      }
    ],
    "SessionStart": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "${CLAUDE_PLUGIN_ROOT}/scripts/claudemem-plugin-start.sh",
            "timeout": 60
          }
        ]
      }
    ],
    "PostToolUse": [
      {
        "matcher": "*",
        "hooks": [
          {
            "type": "command",
            "command": "${CLAUDE_PLUGIN_ROOT}/scripts/claudemem-plugin-observation.sh",
            "timeout": 120
          }
        ]
      }
    ],
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "${CLAUDE_PLUGIN_ROOT}/scripts/claudemem-plugin-summarize.sh",
            "timeout": 120
          }
        ]
      }
    ]
  }
}
```

### Hook 数据流

#### Setup Hook

```bash
# 触发时机：插件安装或首次启动
claudemem-plugin setup
→ 初始化存储 (~/.claude-mem/store.cmem)
→ 启动守护进程 (如果未运行)
→ 配置环境变量
```

#### SessionStart Hook

```bash
# 触发时机：Claude Code 会话开始
claudemem-plugin start
→ 创建新的 Session ID
→ 记录会话开始时间
→ 准备观察记录存储
```

#### PostToolUse Hook

```bash
# 触发时机：任何工具调用后
# 输入：JSON 格式的工具调用信息
{
  "session_id": "...",
  "tool_name": "Read",
  "tool_input": {...},
  "tool_response": {...}
}
→ claudemem-plugin observation --input <json>
→ 解析工具使用信息
→ 提取关键内容（facts、files、concepts）
→ 存储为 Observation
```

#### Stop Hook

```bash
# 触发时机：Claude Code 会话结束
claudemem-plugin summarize
→ 收集会话中的所有 Observations
→ 生成会话摘要（Summary）
→ 提取关键决策和学习点
→ 持久化到存储
```

### Wrapper 脚本

每个 Hook 通过 wrapper 脚本执行，脚本使用 `jq` 解析 JSON 输入：

**启动脚本示例** (`claudemem-plugin-start.sh`):

```bash
#!/bin/bash
# claudemem-plugin-start.sh

# 读取 JSON 输入
SESSION_ID=$(jq -r '.session_id' < /dev/stdin)

# 调用 CLI 工具
claudemem-plugin start --session-id "$SESSION_ID"

# 返回结果
echo '{"status": "ok", "session_id": "'"$SESSION_ID"'"}'
```

**观察记录脚本示例** (`claudemem-plugin-observation.sh`):

```bash
#!/bin/bash
# claudemem-plugin-observation.sh

# 解析 JSON 输入
SESSION_ID=$(jq -r '.session_id' < /dev/stdin)
TOOL_NAME=$(jq -r '.tool_name' < /dev/stdin)
TOOL_INPUT=$(jq -c '.tool_input' < /dev/stdin)
TOOL_RESPONSE=$(jq -c '.tool_response' < /dev/stdin)

# 构造 Observation JSON
OBSERVATION_JSON=$(jq -n \
  --arg session_id "$SESSION_ID" \
  --arg tool_name "$TOOL_NAME" \
  --arg input "$TOOL_INPUT" \
  --arg response "$TOOL_RESPONSE" \
  '{
    session_id: $session_id,
    type: "discovery",
    content: {
      tool: $tool_name,
      input: $input,
      response: $response
    }
  }')

# 存储 Observation
claudemem-plugin observation --json "$OBSERVATION_JSON"
```

## Slash 命令

### 可用命令

ClaudeMem 提供了 2 个 Slash 命令：

| 命令 | 描述 | 参数提示 |
|------|------|----------|
| **/do** | 使用子代理执行计划 | `[task or plan reference]` |
| **/make-plan** | 创建实施计划 | `[feature or task description]` |

### /do 命令

**用途**：部署子代理执行所有工作

**工作流程**：
1. 为每个阶段部署独立的"实施"子代理
2. 复制文档中的模式，不发明新 API
3. 在代码注释中引用文档来源
4. 每个阶段后部署验证子代理

**防止失败模式**：
- ❌ 不要发明"应该"存在的 API - 先验证文档
- ❌ 不要添加未记录的参数 - 使用精确签名
- ❌ 不要跳过验证 - 部署验证子代理并运行检查清单
- ❌ 不要在验证通过前提交（或未经 orchestrator 明确批准）

**完整命令定义** 见 `.claude-plugin/commands/do.md`

### /make-plan 命令

**用途**：创建可连续在新聊天上下文中执行的阶段式计划

**工作流程**：

#### 阶段 0：文档发现（必须第一）
在规划实施前，必须部署"文档发现"子代理：
1. 搜索并阅读相关文档、示例和现有模式
2. 识别实际可用的 API、方法和签名
3. 创建简短的"允许的 API"列表，引用具体文档来源
4. 注明要避免的反模式（不存在的方法、废弃的参数）

#### 每个实施阶段必须包括：
1. **实施内容** - 框架任务以从文档复制，而非转换现有代码
   - ✅ 好："从 docs/examples.ts:45-60 复制 V2 会话模式"
   - ❌ 坏："迁移现有代码到 V2"
2. **文档引用** - 引用要遵循的模式的特定文件/行
3. **验证检查清单** - 如何证明此阶段有效（测试、grep 检查）
4. **反模式保护** - 什么不做（发明的 API、未记录的参数）

#### 最终阶段：验证
1. 验证所有实施与文档匹配
2. 检查反模式（grep 已知坏模式）
3. 运行测试确认功能

**核心原则**：
- 文档可用性 ≠ 使用：明确要求阅读文档
- 任务框架很重要：将代理指向文档，而不仅仅是结果
- 验证 > 假设：要求证明，而非对 API 的假设
- 会话边界：每个阶段应自包含，有自己的文档引用

**完整命令定义** 见 `.claude-plugin/commands/make-plan.md`

## 自定义模式

### Code 模式

Code 模式专为软件开发工作设计，包含 6 种观察类型和 22 个领域概念。

#### 观察类型 (Observation Types)

| 类型 ID | 标签 | 描述 | Emoji |
|---------|------|------|-------|
| `bugfix` | Bug Fix | 修复了损坏的内容 | 🔴 |
| `feature` | Feature | 添加了新功能 | 🟣 |
| `refactor` | Refactor | 代码重构，行为不变 | 🔄 |
| `change` | Change | 通用修改（文档、配置等） | ✅ |
| `discovery` | Discovery | 了解现有系统 | 🔵 |
| `decision` | Decision | 架构/设计选择及其理由 | ⚖️ |

#### 领域概念 (Domain Concepts)

**通用知识类别**：
- `how-it-works` - 理解机制
- `why-it-exists` - 目的或理由
- `what-changed` - 所做的修改
- `problem-solution` - 问题及其修复
- `gotcha` - 陷阱或边缘情况
- `pattern` - 可重用的方法
- `trade-off` - 决策的优缺点

**技术领域**：
- `authentication` - 身份验证和登录
- `authorization` - 权限和访问控制
- `api` - 应用程序编程接口
- `database` - 数据持久化和查询
- `testing` - 测试覆盖和质量保证
- `deployment` - 发布和交付流程
- `security` - 漏洞和保护
- `performance` - 优化和速度
- `ui` - 用户界面和前端
- `backend` - 服务器端逻辑和服务
- `devops` - 基础设施和自动化
- `documentation` - 文档和指南
- `error-handling` - 异常管理
- `async` - 异步操作
- `memory` - 内存管理

### 模式配置

每个模式是一个 JSON 文件，定义了：

```json
{
  "name": "Code Development",
  "description": "Software development and engineering work",
  "version": "1.0.0",
  "observation_types": [
    {
      "id": "bugfix",
      "label": "Bug Fix",
      "description": "Something was broken, now fixed",
      "emoji": "🔴",
      "work_emoji": "🛠️"
    }
    // ... 更多类型
  ],
  "observation_concepts": [
    {
      "id": "authentication",
      "label": "Authentication",
      "description": "User identity verification and login"
    }
    // ... 更多概念
  ],
  "prompts": {
    "system_identity": "...",
    "observer_role": "...",
    "recording_focus": "...",
    // ... 更多提示
  }
}
```

### 模式切换

在 Claude Code 中切换模式：

```
 Claude: 你好！我在 Code 模式下准备帮助你进行软件开发工作。

 这个模式会跟踪：
 - 🔴 Bug 修复
 - 🟣 功能开发
 - 🔄 代码重构
 - ✅ 配置更改
 - 🔵 系统发现
 - ⚖️ 设计决策

你想做什么？
```

## 安装配置

### 前置条件

1. **Rust 工具链**
   ```bash
   rustc --version  # 应 >= 1.77.0
   cargo --version
   ```

2. **jq** - JSON 处理工具
   ```bash
   # macOS
   brew install jq

   # Linux
   sudo apt-get install jq

   # 验证安装
   jq --version
   ```

### 构建插件

```bash
# 克隆仓库
git clone https://github.com/yourusername/claudemem-rust.git
cd claudemem-rust

# 构建 Release 版本
cargo build --release -p claudemem-plugin

# 验证构建
./target/release/claudemem-plugin --version
# 输出: claudemem-plugin 0.1.0
```

### 安装到项目

```bash
# 复制插件目录到你的项目
cp -r .claude-plugin /path/to/your/project/

# 或创建符号链接（开发时推荐）
ln -s $(pwd)/.claude-plugin /path/to/your/project/.claude-plugin
```

### 配置 PATH

```bash
# 添加到 PATH（临时）
export PATH="$PATH:$PWD/target/release"

# 或永久添加到 shell 配置
echo 'export PATH="$PATH:/path/to/claudemem-rust/target/release"' >> ~/.zshrc
source ~/.zshrc
```

### 启动守护进程

```bash
# 启动 claudemem-daemon
claudemem-daemon start

# 验证运行
claudemem-daemon status
# 输出: Daemon is running (PID: xxxxx) on port 37778
```

### 配置环境变量（可选）

```bash
# 设置存储路径
export CLAUDEMEM_STORE=~/.claude-mem/store.cmem

# 设置守护进程端口
export CLAUDEMEM_PORT=37778

# 启用调试日志
export CLAUDEMEM_LOG=debug
```

### 验证安装

```bash
# 1. 检查守护进程
claudemem-daemon status
# ✓ Daemon is running

# 2. 检查插件 CLI
claudemem-plugin --help
# ✓ Usage: claudemem-plugin [COMMAND]

# 3. 测试存储
claudemem query "test"
# ✓ Search completed (0 results)
```

## 工作原理

### 完整工作流

```
┌──────────────────┐
│ Claude Code 启动 │
└────────┬─────────┘
         │
         ▼
┌──────────────────┐
│ Setup Hook 触发  │
│ • 初始化存储     │
│ • 启动守护进程   │
└────────┬─────────┘
         │
         ▼
┌──────────────────┐
│ SessionStart Hook│
│ • 创建 Session   │
│ • 记录开始时间   │
└────────┬─────────┘
         │
         ▼
┌──────────────────────────┐
│ 用户工作（工具调用循环）  │
└────────┬─────────────────┘
         │
         ▼
┌──────────────────┐
│ PostToolUse Hook │
│ • 解析工具调用   │
│ • 提取关键信息   │
│ • 存储 Observation│
└────────┬─────────┘
         │
         ▼
┌─────────────────────────────┐
│ 用户关闭 Claude Code        │
└────────┬────────────────────┘
         │
         ▼
┌──────────────────┐
│ Stop Hook        │
│ • 收集所有记录   │
│ • 生成摘要       │
│ • 持久化存储     │
└──────────────────┘
```

### 数据模型

#### Session（会话）

```rust
pub struct Session {
    pub id: String,           // UUID
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub project: String,       // 项目路径
    pub metadata: HashMap<String, Value>,
}
```

#### Observation（观察记录）

```rust
pub struct Observation {
    pub id: String,
    pub session_id: String,
    pub timestamp: DateTime<Utc>,
    pub observation_type: String,  // bugfix/feature/refactor/etc
    pub content: String,
    pub concepts: Vec<String>,     // 领域标签
    pub files: Vec<String>,        // 涉及的文件
}
```

#### Summary（摘要）

```rust
pub struct Summary {
    pub id: String,
    pub session_id: String,
    pub created_at: DateTime<Utc>,
    pub investigated: String,   // 已探索的内容
    pub learned: String,        # 学到的知识
    pub completed: String,      // 完成的工作
    pub next_steps: String,     // 下一步计划
    pub notes: String,          // 额外见解
}
```

### 数据流示例

**场景**：用户使用 Read 工具读取文件

```
1. Claude Code 调用 Read 工具
   → 工具输入: { "file_path": "src/main.rs" }

2. PostToolUse Hook 触发
   → 传递 JSON 到 wrapper 脚本

3. claudemem-plugin-observation.sh 处理
   → jq 解析 JSON
   → 提取: file_path, file_content
   → 构造 Observation:
      {
        "type": "discovery",
        "concepts": ["how-it-works", "api"],
        "content": "读取 src/main.rs 了解程序入口",
        "files": ["src/main.rs"]
      }

4. 调用 claudemem-plugin observation
   → 发送到守护进程 API
   → 存储到 ~/.claude-mem/store.cmem

5. 返回成功
   → {"status": "ok", "observation_id": "..."}
```

## 扩展开发

### 创建自定义 Slash 命令

1. **创建命令文件**
   ```bash
   # 在 .claude-plugin/commands/ 下创建
   touch .claude-plugin/commands/my-command.md
   ```

2. **编写命令定义**
   ```markdown
   ---
   description: "My custom command"
   argument-hint: "[optional input]"
   ---

   You are a SPECIALIST for this task.

   Instructions for what to do...
   ```

3. **使用命令**
   ```
   在 Claude Code 中输入:
   /my-command some input

   Claude 会使用命令定义中的提示词
   ```

### 创建自定义模式

1. **创建模式文件**
   ```bash
   # 在 .claude-plugin/modes/ 下创建
   touch .claude-plugin/modes/my-mode.json
   ```

2. **定义模式结构**
   ```json
   {
     "name": "My Mode",
     "description": "Mode for specific workflow",
     "version": "1.0.0",
     "observation_types": [
       {
         "id": "custom-type",
         "label": "Custom Type",
         "description": "Description",
         "emoji": "⭐",
         "work_emoji": "💼"
       }
     ],
     "observation_concepts": [
       {
         "id": "custom-concept",
         "label": "Custom Concept",
         "description": "Description"
       }
     ],
     "prompts": {
       "system_identity": "You are...",
       "observer_role": "Your job is...",
       ...
     }
   }
   ```

3. **激活模式**
   ```
   Claude Code 会自动加载新模式
   通过模式选择界面切换
   ```

### 扩展 Hook 功能

1. **修改 hooks.json**
   ```json
   {
     "hooks": {
       "UserPromptSubmit": [
         {
           "hooks": [
             {
               "type": "command",
               "command": "${CLAUDE_PLUGIN_ROOT}/scripts/my-hook.sh",
               "timeout": 60
             }
           ]
         }
       ]
     }
   }
   ```

2. **创建 Hook 脚本**
   ```bash
   #!/bin/bash
   # .claude-plugin/scripts/my-hook.sh

   # 读取 stdin JSON
   INPUT=$(cat /dev/stdin)

   # 处理逻辑
   # ...

   # 返回 JSON 结果
   echo '{"status": "ok"}'
   ```

3. **测试 Hook**
   ```bash
   # 模拟输入
   echo '{"session_id": "test"}' | \
     .claude-plugin/scripts/my-hook.sh
   ```

## 故障排查

### 常见问题

#### 1. 守护进程未启动

**症状**：
```
Error: Failed to connect to daemon
```

**诊断**：
```bash
# 检查守护进程状态
claudemem-daemon status
```

**解决方案**：
```bash
# 启动守护进程
claudemem-daemon start

# 如果启动失败，查看日志
claudemem-daemon logs

# 常见原因：
# - 端口 37778 被占用 → 修改端口配置
# - 存储目录无权限 → 检查 ~/.claude-mem 权限
# - 二进制文件缺失 → 重新编译
```

#### 2. Hook 脚本执行失败

**症状**：
```
Hook command failed with exit code 127
```

**诊断**：
```bash
# 手动测试 Hook 脚本
echo '{"session_id": "test"}' | \
  .claude-plugin/scripts/claudemem-plugin-start.sh
```

**解决方案**：
```bash
# 检查脚本权限
chmod +x .claude-plugin/scripts/*.sh

# 检查 jq 是否安装
jq --version

# 检查 claudemem-plugin 是否在 PATH 中
which claudemem-plugin

# 常见原因：
# - 脚本无执行权限 → chmod +x
# - jq 未安装 → brew/apt install jq
# - claudemem-plugin 不在 PATH → export PATH
```

#### 3. 存储损坏

**症状**：
```
Error: Failed to open store: Invalid data
```

**诊断**：
```bash
# 检查存储文件
ls -lh ~/.claude-mem/store.cmem

# 尝试导出数据
claudemem export --backup
```

**解决方案**：
```bash
# 备份现有存储
cp ~/.claude-mem/store.cmem ~/.claude-mem/store.cmem.backup

# 重新初始化（会丢失数据）
rm ~/.claude-mem/store.cmem
claudemem-plugin setup

# 从备份恢复（如果可能）
claudemem import --backup ~/.claude-mem/store.cmem.backup
```

#### 4. 观察记录未保存

**症状**：
```
Query returns no results despite tool use
```

**诊断**：
```bash
# 检查 Observation 存储数量
claudemem query "" --count

# 检查最近的 Observations
claudemem timeline --limit 10
```

**解决方案**：
```bash
# 验证守护进程连接
curl http://localhost:37778/health

# 检查 Hook 日志
# 在 Claude Code 中查看 Hook 执行输出

# 手动添加测试 Observation
echo '{"session_id":"test","type":"discovery","content":"test"}' | \
  claudemem-plugin observation --json -

# 查询验证
claudemem query "test"
```

#### 5. 内存占用过高

**症状**：
```
Daemon process using >1GB memory
```

**诊断**：
```bash
# 检查进程内存
ps aux | grep claudemem-daemon

# 检查存储大小
du -sh ~/.claude-mem/
```

**解决方案**：
```bash
# 清理旧会话
claudemem cleanup --days 30

# 导出并重建存储
claudemem export --archive backup.zip
rm ~/.claude-mem/store.cmem
claudemem import --archive backup.zip

# 调整内存限制
export CLAUDEMEM_CACHE_SIZE=1000
claudemem-daemon restart
```

### 调试技巧

#### 启用详细日志

```bash
# 设置日志级别
export CLAUDEMEM_LOG=debug
export RUST_LOG=debug

# 重启守护进程
claudemem-daemon restart

# 查看日志
claudemem-daemon logs --follow
```

#### 测试 Hook 交互

```bash
# 创建测试 JSON 文件
cat > test-hook-input.json << EOF
{
  "session_id": "test-session-123",
  "tool_name": "Read",
  "tool_input": {"file_path": "test.rs"},
  "tool_response": "content"
}
EOF

# 测试 Hook 脚本
cat test-hook-input.json | \
  .claude-plugin/scripts/claudemem-plugin-observation.sh
```

#### 验证 JSON 解析

```bash
# 使用 jq 验证 JSON
echo '{"key":"value"}' | jq '.'
echo '{"key":"value"}' | jq '.key'

# 解析嵌套 JSON
echo '{"nested":{"key":"value"}}' | jq '.nested.key'
```

#### 检查文件权限

```bash
# 检查插件目录权限
ls -la .claude-plugin/
ls -la .claude-plugin/scripts/
ls -la .claude-plugin/hooks/

# 修复权限
chmod -R 755 .claude-plugin/
chmod +x .claude-plugin/scripts/*.sh
```

### 性能优化

#### 减少观察记录数量

```bash
# 只记录重要工具
# 在 hooks.json 中修改 matcher:
{
  "PostToolUse": [
    {
      "matcher": "Read|Write|Edit",  // 只匹配这些工具
      "hooks": [...]
    }
  ]
}
```

#### 批量处理观察记录

```bash
# 调整 Hook 超时时间
{
  "timeout": 300  // 增加到 5 分钟
}
```

#### 使用缓存

```bash
# 启用内存缓存
export CLAUDEMEM_CACHE_ENABLED=true
export CLAUDEMEM_CACHE_SIZE=2000

claudemem-daemon restart
```

## 相关文档

- [01. 安装指南](01-installation.md) - 详细的安装步骤
- [02. 快速开始](02-quickstart.md) - 5 分钟上手指南
- [03. 架构说明](03-architecture.md) - 系统架构设计
- [04. CLI 命令参考](04-cli-reference.md) - 命令行工具详解
- [06. MCP 集成指南](06-mcp-integration.md) - MCP 服务器集成
- [10. 故障排查](10-troubleshooting.md) - 完整故障排查指南

## 参考资源

- **官方文档**: [Claude Code Plugins](https://docs.claude.com/en/docs/claude-code/plugins)
- **示例代码**: [claude-code plugins](https://github.com/anthropics/claude-code/tree/main/plugins)
- **原项目**: [claude-mem TypeScript](https://github.com/newman101/claude-mem)
- **Rust 实现**: [claudemem-rust](https://github.com/yourusername/claudemem-rust)
