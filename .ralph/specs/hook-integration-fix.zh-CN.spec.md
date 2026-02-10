# ClaudeMem Rust Hook集成修复规范

**版本:** 0.1.1
**日期:** 2026-02-09
**状态:** 规范阶段
**优先级:** P1

---

## 摘要

本规范定义了ClaudeMem Rust插件Hook集成中SessionStart Hook的API契约不匹配问题的修复方案。通过分析Claude Code CLI实际发送的JSON数据格式，调整Hook wrapper脚本和claudemem-plugin CLI以正确解析和处理。

**核心问题:** Claude Code CLI发送`session_id`和`workspace`字段，但claudemem-plugin API期望`project`和`user_prompt`字段，导致SessionStart Hook无法正常工作。

---

## 功能背景

### 当前状态

根据真实安装验证报告（mem-1770647538-7063），插件整体完成度95%：

| 组件 | 状态 | 完成度 |
|------|------|--------|
| MCP服务器 | ✅ 完成 | 100% |
| Setup Hook | ✅ 工作 | 100% |
| SessionStart Hook | ⚠️ 部分工作 | 85% |
| PostToolUse Hook | ✅ 工作 | 100% |
| Stop Hook | ✅ 工作 | 100% |

### 问题分析

**SessionStart Hook流程:**
```
Claude Code CLI
  ↓ (JSON via stdin)
{ "session_id": "abc123", "workspace": "/path/to/project" }
  ↓
hooks/hooks.json → claudemem-plugin/scripts/start.sh
  ↓ (jq解析字段)
session_id=${json_payload}.session_id
workspace=${json_payload}.workspace
  ↓
claudemem-plugin start --session-id <session_id> --project <workspace>
```

**问题:**
1. Claude Code CLI发送的字段名是`workspace`，不是`project`
2. Claude Code CLI **不发送**`user_prompt`字段
3. claudemem-plugin CLI期望`--project`参数，但wrapper脚本传递`--workspace`
4. API契约不匹配导致参数解析失败

### 真实数据流验证

**Claude Code CLI实际发送:**
```json
{
  "session_id": "session_abc123",
  "workspace": "/Users/user/Documents/project"
}
```

**claudemem-plugin当前期望:**
```rust
// claudemem-plugin/src/commands/start.rs
struct StartArgs {
    #[arg(long)]
    session_id: String,

    #[arg(long)]
    project: String,  // ❌ 期望project但收到workspace

    #[arg(long)]
    user_prompt: Option<String>,  // ❌ 期望此字段但CLI不发送
}
```

---

## 验收标准

### AC1: Hook Wrapper脚本字段映射

**Given** Claude Code CLI发送SessionStart事件
**When** hooks.json触发start.sh脚本
**Then** 脚本应正确映射字段名并调用claudemem-plugin

**实现要求:**
```bash
# .claude-plugin/scripts/start.sh
SESSION_ID=$(echo "$json_payload" | jq -r '.session_id')
WORKSPACE=$(echo "$json_payload" | jq -r '.workspace')

# 字段名映射: workspace → project
claudemem-plugin start \
  --session-id "$SESSION_ID" \
  --project "$WORKSPACE"  # ✅ 映射workspace到project参数
```

**验证方法:**
```bash
# 模拟Claude Code调用
echo '{"session_id":"test123","workspace":"/tmp/project"}' | \
  .claude-plugin/scripts/start.sh

# 应成功调用claudemem-plugin start
# 检查日志: ~/.claude-mem/hooks.log
tail -f ~/.claude-mem/hooks.log
# 应看到: [2026-02-09 XX:XX:XX] SessionStart: session=test123, project=/tmp/project
```

### AC2: claudemem-plugin CLI参数兼容

**Given** wrapper脚本传递`--project`参数
**When** claudemem-plugin start命令执行
**Then** 应正确解析参数并创建会话

**当前实现问题:**
```rust
// ❌ 旧实现: 不接受workspace作为project的同义词
#[arg(long)]
project: String,
```

**修复方案1: 参数别名（推荐）**
```rust
#[arg(long, alias = "workspace")]
project: String,
```

**修复方案2: 接受两个独立参数**
```rust
#[arg(long)]
project: Option<String>,

#[arg(long)]
workspace: Option<String>,

// 在验证逻辑中: project.or(workspace).expect("需要project或workspace")
```

**验证方法:**
```bash
# 测试两种调用方式都工作
claudemem-plugin start --session-id test123 --project /tmp/project
claudemem-plugin start --session-id test123 --workspace /tmp/project

# 都应成功创建会话
```

### AC3: 移除user_prompt依赖

**Given** SessionStart Hook不接收user_prompt
**When** claudemem-plugin start命令执行
**Then** 应在没有user_prompt时正常工作

**当前实现问题:**
```rust
#[arg(long)]
user_prompt: Option<String>,  // ✅ 已经是Option，但可能在不该用的地方使用了
```

**需要检查的位置:**
- start.rs命令逻辑
- daemon API调用
- 日志记录

**修复要求:**
- 确保所有`user_prompt`使用都是`Option<String>`类型
- 在未提供时使用默认值或跳过相关逻辑
- 不因缺少user_prompt而失败

**验证方法:**
```bash
# 不提供user_prompt应正常工作
claudemem-plugin start --session-id test123 --project /tmp/project

# 应看到成功消息，不应有user_prompt相关错误
```

### AC4: 集成测试通过

**Given** 所有修复已实现
**When** 运行集成测试套件
**Then** 所有Hook相关测试应通过

**测试场景:**
```bash
# .claude-plugin/test-integration.sh
# 测试8: SessionStart Hook
test_session_start_hook() {
    local test_payload='{"session_id":"test_'$(date +%s)'","workspace":"/tmp/test_project"}'

    # 调用start.sh
    echo "$test_payload" | .claude-plugin/scripts/start.sh

    # 验证daemon API收到正确数据
    local session_id=$(echo "$test_payload" | jq -r '.session_id')
    local workspace=$(echo "$test_payload" | jq -r '.workspace')

    # 检查会话是否创建
    curl -s "http://localhost:37778/api/sessions?session_id=$session_id" | \
      jq -e '.sessions | length > 0'

    assert_eq "0" $? "SessionStart hook创建会话失败"
}
```

**预期结果:**
- ✅ 所有41个集成测试通过
- ✅ SessionStart Hook测试通过
- ✅ Hook日志显示正确的session_id和project

### AC5: 端到端验证

**Given** 插件已正确安装
**When** 启动真实Claude Code会话
**Then** SessionStart Hook应自动触发并记录会话

**验证步骤:**
```bash
# 1. 清空日志
> ~/.claude-mem/hooks.log

# 2. 启动Claude Code
open -a "Claude Code"

# 3. 在新会话中输入测试消息
# "请记住: 这个会话用于测试SessionStart Hook"

# 4. 检查日志
cat ~/.claude-mem/hooks.log

# 应看到:
# [2026-02-09 XX:XX:XX] SessionStart: session=xxx, project=/current/path
```

**成功标准:**
- ✅ 日志中出现SessionStart记录
- ✅ session_id格式正确
- ✅ project路径正确（当前工作目录）
- ✅ 无错误或警告

---

## 边界条件和错误处理

### 错误场景1: 缺少session_id

**场景:** Hook JSON中缺少session_id字段

**处理:**
```bash
# start.sh
SESSION_ID=$(echo "$json_payload" | jq -r '.session_id')

if [ -z "$SESSION_ID" ] || [ "$SESSION_ID" = "null" ]; then
    echo "错误: 缺少session_id字段" >&2
    logger -t claudemem-hook "SessionStart失败: 缺少session_id"
    exit 1
fi
```

### 错误场景2: 缺少workspace

**场景:** Hook JSON中缺少workspace字段

**处理:**
```bash
# start.sh
WORKSPACE=$(echo "$json_payload" | jq -r '.workspace')

if [ -z "$WORKSPACE" ] || [ "$WORKSPACE" = "null" ]; then
    # 使用当前目录作为默认值
    WORKSPACE=$(pwd)
    logger -t claudemem-hook "SessionStart: 未提供workspace，使用当前目录: $WORKSPACE"
fi
```

### 错误场景3: Daemon未运行

**场景:** claudemem-plugin start无法连接到daemon

**处理:**
```rust
// start.rs
if let Err(e) = daemon_api.create_session(&session_id, &project) {
    eprintln!("❌ 无法连接到ClaudeMem daemon: {}", e);
    eprintln!("请确保daemon运行: claudemem-daemon start");
    eprintln!("或使用: claudemem-plugin setup");
    std::process::exit(1);
}
```

---

## 实施方案

### 修复步骤

#### Step 1: 更新start.sh脚本（30分钟）

**文件:** `.claude-plugin/scripts/start.sh`

**当前代码:**
```bash
#!/bin/bash
json_payload=$(cat)
session_id=$(echo "$json_payload" | jq -r '.session_id')
workspace=$(echo "$json_payload" | jq -r '.workspace')

claudemem-plugin start --session-id "$session_id" --project "$workspace"
```

**问题:** 代码已经正确映射了workspace→project，但需要验证

**修复:**
```bash
#!/bin/bash
set -euo pipefail

json_payload=$(cat)
SESSION_ID=$(echo "$json_payload" | jq -r '.session_id')
WORKSPACE=$(echo "$json_payload" | jq -r '.workspace')

# 验证必需字段
if [ -z "$SESSION_ID" ] || [ "$SESSION_ID" = "null" ]; then
    echo "错误: 缺少session_id" >&2
    exit 1
fi

# 使用默认值
if [ -z "$WORKSPACE" ] || [ "$WORKSPACE" = "null" ]; then
    WORKSPACE=$(pwd)
fi

# 字段映射: workspace → project
claudemem-plugin start \
    --session-id "$SESSION_ID" \
    --project "$WORKSPACE"
```

#### Step 2: 更新claudemem-plugin CLI（1小时）

**文件:** `claudemem-plugin/src/commands/start.rs`

**选项1: 添加workspace别名（推荐）**
```rust
#[derive(Parser, Debug)]
struct StartArgs {
    #[arg(long)]
    session_id: String,

    #[arg(long, alias = "workspace")]
    project: String,

    #[arg(long)]
    user_prompt: Option<String>,
}
```

**选项2: 接受两个参数**
```rust
#[derive(Parser, Debug)]
struct StartArgs {
    #[arg(long)]
    session_id: String,

    #[arg(long)]
    project: Option<String>,

    #[arg(long)]
    workspace: Option<String>,

    #[arg(long)]
    user_prompt: Option<String>,
}

impl StartArgs {
    fn get_project(&self) -> &str {
        self.project
            .as_deref()
            .or(self.workspace.as_deref())
            .expect("需要--project或--workspace参数")
    }
}
```

**推荐:** 选项1更简洁，向后兼容

#### Step 3: 验证daemon API兼容（30分钟）

**检查:** `claudemem-daemon/src/handlers.rs`

**确认API接受:**
```rust
#[derive(Deserialize)]
struct CreateSessionRequest {
    session_id: String,
    project: String,  // ✅ 确认字段名是project
    user_prompt: Option<String>,  // ✅ 确认是Optional
}
```

**验证:**
```bash
# 测试API端点
curl -X POST http://localhost:37778/api/sessions \
  -H "Content-Type: application/json" \
  -d '{
    "session_id": "test123",
    "project": "/tmp/project",
    "user_prompt": null
  }'

# 应返回: {"status":"ok","session_id":"test123"}
```

#### Step 4: 更新集成测试（1小时）

**文件:** `.claude-plugin/test-integration.sh`

**添加新测试:**
```bash
test_session_start_hook_field_mapping() {
    local test_payload='{"session_id":"test_mapping","workspace":"/tmp/test_workspace"}'

    # 调用start.sh
    echo "$test_payload" | .claude-plugin/scripts/start.sh

    # 验证API收到project参数（不是workspace）
    local response=$(curl -s "http://localhost:37778/api/sessions?session_id=test_mapping")
    local project=$(echo "$response" | jq -r '.sessions[0].project')

    assert_eq "/tmp/test_workspace" "$project" "字段映射失败: workspace→project"
}

test_session_start_without_workspace() {
    local test_payload='{"session_id":"test_noworkspace"}'

    # 调用start.sh（缺少workspace）
    echo "$test_payload" | .claude-plugin/scripts/start.sh

    # 验证使用当前目录作为默认值
    local response=$(curl -s "http://localhost:37778/api/sessions?session_id=test_noworkspace")
    local project=$(echo "$response" | jq -r '.sessions[0].project')

    # project应该是当前目录
    assert_eq "$(pwd)" "$project" "默认workspace值错误"
}
```

#### Step 5: 端到端验证（1小时）

**测试步骤:**
1. 重新编译claudemem-plugin
2. 重启daemon
3. 清空hooks日志
4. 启动Claude Code新会话
5. 验证SessionStart Hook触发
6. 检查日志中的字段值

---

## 非功能性需求

### 性能要求

- Hook执行时间: <100ms（本地调用）
- 不阻塞Claude Code启动

### 兼容性要求

- 向后兼容现有API
- 不影响其他Hook（Setup/PostToolUse/Stop）
- 支持所有平台（macOS/Linux/Windows）

### 可维护性要求

- 清晰的错误消息
- 完整的日志记录
- 测试覆盖率100%

---

## 不包含范围

本规范**不包含**：
- 其他Hook的修改（Setup/PostToolUse/Stop已工作）
- MCP服务器的修改（已完成）
- Daemon API的重大变更（仅字段映射）

---

## 变更历史

| 版本 | 日期 | 变更 | 作者 |
|------|------|------|------|
| 0.1.1 | 2026-02-09 | Hook集成修复规范 | Ralph |

---

## 参考资料

- 真实安装验证报告: `claudedocs/real-installation-verification-report.zh-CN.md`
- Hook实现报告: `claudedocs/plugin-installation-findings.zh-CN.md`
- Claude Code插件文档: https://docs.claude.com/en/docs/claude-code/plugins

---

**规范状态:** 📋 待审核
**下一步:** 提交Spec Critic审核 → Implementer实施 → 验证测试
