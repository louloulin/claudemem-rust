# ClaudeMem-Rust Claude Code Plugin 安装规范

## 概述 (Summary)

本规范定义了如何将 Rust 实现的 claudemem-rust 作为 Claude Code 插件进行完整安装、配置和验证的全流程。Rust 版本是 TypeScript claude-mem 的高性能替代实现，提供 10x 启动速度提升、8x 内存节省和 94% 二进制大小减小。

**关键差异**：
- **TypeScript 版本**：使用 Bun runtime + worker-service.cjs (~1.8MB) + stdio MCP
- **Rust 版本**：使用原生 binary + HTTP daemon + 可选的 stdio 模式

本规范基于以下分析：
1. TypeScript claude-mem 插件实现（位于 `../claude-mem/plugin/`）
2. Claude Code 官方插件文档（https://docs.claude.com/en/docs/claude-code/plugins）
3. Rust claudemem-rust 当前的架构和组件

## 验收标准 (Acceptance Criteria)

### AC1: 插件目录结构完整性

**Given** 用户在 claudemem-rust 项目根目录
**When** 检查 `.claude-plugin/` 目录结构
**Then** 应包含以下所有必需文件和目录：

```
.claude-plugin/
├── plugin.json          # 插件元数据
├── .mcp.json           # MCP 服务器配置
├── marketplace.json    # 市场清单（可选）
├── CLAUDE.md           # Claude Code 使用文档
├── INSTALL.md          # 安装指南
├── TESTING.md          # 测试指南
├── hooks/
│   └── hooks.json      # Hook 事件处理配置
├── commands/           # Slash 命令（可选）
│   ├── do.md
│   └── make-plan.md
├── modes/              # 行为模式（可选）
│   ├── code.json
│   └── code--zh.json
├── scripts/            # 包装脚本
│   ├── setup.sh
│   ├── claudemem-plugin-start.sh
│   ├── claudemem-plugin-observation.sh
│   └── claudemem-plugin-summarize.sh
├── bin/                # 预编译二进制文件
│   ├── claudemem-mcp       # MCP 服务器 binary
│   └── claudemem-plugin    # Hook 命令 binary
└── ui/                 # Web UI（可选）
    └── viewer.html
```

**验证方法**：
```bash
test -f .claude-plugin/plugin.json
test -f .claude-plugin/.mcp.json
test -f .claude-plugin/hooks/hooks.json
test -f .claude-plugin/bin/claudemem-mcp
test -f .claude-plugin/bin/claudemem-plugin
test -x .claude-plugin/bin/claudemem-mcp
test -x .claude-plugin/bin/claudemem-plugin
```

### AC2: 二进制文件构建和配置

**Given** Rust 工具链已安装（rustc, cargo）
**When** 执行构建命令
**Then** 应生成两个可执行二进制文件：

```bash
# 构建 MCP 服务器（stdio 模式）
cargo build --release -p claudemem-mcp

# 构建 Hook 命令工具
cargo build --release -p claudemem-plugin

# 复制到插件 bin 目录
cp target/release/claudemem-mcp .claude-plugin/bin/
cp target/release/claudemem-plugin .claude-plugin/bin/
```

**二进制要求**：
1. **claudemem-mcp**：
   - 支持 `--mode stdio` 参数（JSON-RPC via stdin/stdout）
   - 支持 `--daemon-url http://localhost:37778` 参数（HTTP daemon 模式）
   - 退出码：0=成功, 1=配置错误, 2=运行时错误

2. **claudemem-plugin**：
   - 子命令：`start`, `observation`, `summarize`
   - 从 stdin 读取 JSON 输入
   - 通过 HTTP 调用 daemon API（端口 37778）

**验证方法**：
```bash
# 测试 stdio 模式
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}' | \
  .claude-plugin/bin/claudemem-mcp --mode stdio

# 预期输出：{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-03-26",...}}

# 测试 hook 命令
echo '{"session_id":"test","tool_name":"test"}' | \
  .claude-plugin/bin/claudemem-plugin start
```

### AC3: MCP 服务器配置

**Given** `.claude-plugin/.mcp.json` 文件存在
**When** Claude Code 启动并加载插件
**Then** MCP 服务器应正确配置为 stdio 模式

**配置示例**：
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

**环境变量**：
- `CLAUDE_PLUGIN_ROOT`：Claude Code 自动设置，指向插件根目录
- `CLAUDEMEM_STORE`：存储文件路径（默认：`~/.claude-mem/store.cmem`）
- `CLAUDEMEM_PORT`：Daemon 端口（默认：37778）

**验证方法**：
1. 启动 Claude Code
2. 执行 `/help` 命令
3. 应看到 claudemem-rust 提供的工具：`__IMPORTANT`, `search`, `timeline`, `get_observations`

### AC4: Hook 脚本配置

**Given** `.claude-plugin/hooks/hooks.json` 文件存在
**When** Claude Code 触发事件（SessionStart, PostToolUse, Stop）
**Then** 相应的 hook 脚本应被执行

**Hook 配置**：
```json
{
  "description": "ClaudeMem Rust 持久化记忆 Hooks",
  "hooks": {
    "Setup": [
      {
        "hooks": [{
          "type": "command",
          "command": "${CLAUDE_PLUGIN_ROOT}/scripts/setup.sh",
          "timeout": 120
        }]
      }
    ],
    "SessionStart": [
      {
        "hooks": [{
          "type": "command",
          "command": "${CLAUDE_PLUGIN_ROOT}/scripts/claudemem-plugin-start.sh",
          "timeout": 60
        }]
      }
    ],
    "PostToolUse": [
      {
        "matcher": "*",
        "hooks": [{
          "type": "command",
          "command": "${CLAUDE_PLUGIN_ROOT}/scripts/claudemem-plugin-observation.sh",
          "timeout": 120
        }]
      }
    ],
    "Stop": [
      {
        "hooks": [{
          "type": "command",
          "command": "${CLAUDE_PLUGIN_ROOT}/scripts/claudemem-plugin-summarize.sh",
          "timeout": 120
        }]
      }
    ]
  }
}
```

**脚本要求**：
1. **setup.sh**：
   - 检查并启动 daemon（如果未运行）
   - 初始化存储文件（如果不存在）
   - 验证二进制文件权限

2. **claudemem-plugin-start.sh**：
   - 从 stdin 读取 JSON
   - 提取 `session_id`, `project`, `user_prompt`
   - 调用 `claudemem-plugin start` 命令

3. **claudemem-plugin-observation.sh**：
   - 从 stdin 读取 JSON
   - 提取 `session_id`, `tool_name`, `tool_input`, `tool_response`
   - 调用 `claudemem-plugin observation` 命令

4. **claudemem-plugin-summarize.sh**：
   - 从 stdin 读取 JSON
   - 提取 `session_id`
   - 调用 `claudemem-plugin summarize` 命令

**验证方法**：
```bash
# 测试 setup hook
.claude-plugin/scripts/setup.sh

# 验证 daemon 运行
pgrep -f claudemem-daemon

# 测试 observation hook
echo '{"session_id":"abc123","tool_name":"read_file","tool_input":{"path":"/tmp/test"},"tool_response":"content"}' | \
  .claude-plugin/scripts/claudemem-plugin-observation.sh
```

### AC5: Daemon 集成

**Given** claudemem-daemon 已编译并可用
**When** Hook 脚本需要与 daemon 通信
**Then** Daemon 应在端口 37778 运行并提供 REST API

**启动方式**：
```bash
# 方式 1：手动启动
claudemem-daemon --port 37778 --store ~/.claude-mem/store.cmem

# 方式 2：通过 setup hook 自动启动
.claude-plugin/scripts/setup.sh
```

**API 端点**：
- `POST /api/sessions` - 创建新会话
- `POST /api/observations` - 添加观察
- `POST /api/summaries` - 生成摘要
- `GET /api/sessions/:id` - 获取会话详情
- `GET /api/search` - 搜索记忆

**验证方法**：
```bash
# 检查 daemon 运行
curl http://localhost:37778/health

# 预期输出：{"status":"ok"}

# 测试 API
curl -X POST http://localhost:37778/api/sessions \
  -H "Content-Type: application/json" \
  -d '{"project":"test","user_prompt":"hello"}'
```

### AC6: 插件安装流程

**Given** 用户想要安装 claudemem-rust 插件
**When** 执行以下安装步骤
**Then** 插件应成功安装并可被 Claude Code 识别

**安装方式一：从本地安装**

```bash
# 1. 克隆或下载项目
git clone https://github.com/yourusername/claudemem-rust.git
cd claudemem-rust

# 2. 构建 Rust 二进制文件
cargo build --release -p claudemem-mcp -p claudemem-plugin

# 3. 复制二进制文件到插件目录
cp target/release/claudemem-mcp .claude-plugin/bin/
cp target/release/claudemem-plugin .claude-plugin/bin/

# 4. 确保可执行权限
chmod +x .claude-plugin/bin/*

# 5. 添加到 Claude Code 插件市场（本地测试）
mkdir -p ~/.claude-marketplaces
ln -s $(pwd) ~/.claude-marketplaces/claudemem-rust

# 6. 在 Claude Code 中安装
/plugin install claudemem-rust@local
```

**安装方式二：从预构建的二进制安装**

```bash
# 1. 下载预构建的二进制文件
curl -L https://github.com/yourusername/claudemem-rust/releases/download/v0.1.0/claudemem-rust-macos-arm64.tar.gz | tar xz

# 2. 移动到插件目录
mv claudemem-rust ~/.claude-plugins/

# 3. 在 Claude Code 中安装
/plugin install claudemem-rust@local
```

**验证方法**：
```bash
# 检查插件已安装
ls -la ~/.claude-plugins/

# 在 Claude Code 中验证
/help  # 应该看到 claudemem 命令
```

### AC7: 跨平台支持

**Given** 不同操作系统（macOS, Linux, Windows）
**When** 构建和安装插件
**Then** 应为每个平台提供预构建的二进制文件

**构建矩阵**：

| 平台 | 目标三元组 | 输出文件 |
|------|-----------|---------|
| macOS (ARM) | aarch64-apple-darwin | claudemem-rust-macos-arm64.tar.gz |
| macOS (Intel) | x86_64-apple-darwin | claudemem-rust-macos-x64.tar.gz |
| Linux (ARM) | aarch64-unknown-linux-gnu | claudemem-rust-linux-arm64.tar.gz |
| Linux (x64) | x86_64-unknown-linux-gnu | claudemem-rust-linux-x64.tar.gz |
| Windows (x64) | x86_64-pc-windows-msvc | claudemem-rust-win-x64.zip |

**构建命令**：
```bash
# macOS ARM
cargo build --release --target aarch64-apple-darwin -p claudemem-mcp -p claudemem-plugin

# Linux x64
cargo build --release --target x86_64-unknown-linux-gnu -p claudemem-mcp -p claudemem-plugin

# Windows x64
cargo build --release --target x86_64-pc-windows-msvc -p claudemem-mcp -p claudemem-plugin
```

**验证方法**：
```bash
# 检查二进制文件架构
file .claude-plugin/bin/claudemem-mcp
# 输出：Mach-O 64-bit executable arm64 (macOS ARM)
# 输出：ELF 64-bit LSB executable, x86-64 (Linux x64)
# 输出：PE32+ executable (console) x86-64 (Windows)
```

### AC8: 故障排查和日志

**Given** 插件安装或运行出现问题
**When** 需要诊断问题
**Then** 应提供清晰的错误消息和日志输出

**日志位置**：
- Daemon 日志：`~/.claude-mem/daemon.log`
- Hook 脚本日志：`~/.claude-mem/hooks.log`
- MCP 服务器日志：`~/.claude-mem/mcp.log`

**常见问题诊断**：

1. **Daemon 未启动**：
```bash
# 检查端口占用
lsof -i :37778

# 手动启动 daemon
claudemem-daemon --port 37778 --store ~/.claude-mem/store.cmem
```

2. **二进制文件权限错误**：
```bash
# 修复权限
chmod +x .claude-plugin/bin/*
```

3. **MCP 服务器无法连接**：
```bash
# 测试 stdio 模式
echo '{"jsonrpc":"2.0","id":1,"method":"initialize"}' | \
  .claude-plugin/bin/claudemem-mcp --mode stdio
```

4. **Hook 脚本执行失败**：
```bash
# 查看脚本日志
cat ~/.claude-mem/hooks.log

# 手动执行脚本
.claude-plugin/scripts/setup.sh
```

## 输入/输出示例 (Input/Output Examples)

### 示例 1：MCP 握手

**输入**：
```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"claude-code","version":"1.0.0"}}}
```

**输出**：
```json
{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-03-26","capabilities":{"tools":{},"resources":{},"prompts":{}},"serverInfo":{"name":"claudemem-rust","version":"0.1.0"}}}
```

### 示例 2：Hook 脚本输入（PostToolUse）

**输入**（通过 stdin）：
```json
{
  "session_id": "session-abc-123",
  "tool_name": "read_file",
  "tool_input": {
    "file_path": "/path/to/file.rs"
  },
  "tool_response": {
    "content": "file content here..."
  }
}
```

**输出**（通过 stdout）：
```
✓ Observation recorded: session-abc-123/read_file
```

### 示例 3：搜索工具调用

**Claude Code 命令**：
```
搜索记忆: "Rust 性能优化"
```

**MCP 工具调用**：
```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "method": "tools/call",
  "params": {
    "name": "search",
    "arguments": {
      "query": "Rust 性能优化",
      "limit": 10
    }
  }
}
```

**返回结果**：
```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "result": {
    "content": [
      {
        "type": "text",
        "text": "找到 3 条相关记忆:\n1. [mem-001] Rust 性能优化技巧...\n2. [mem-002] 使用 Cargo profile...\n3. [mem-003] 零成本抽象..."
      }
    ]
  }
}
```

## 边界情况和错误处理 (Edge Cases and Error Conditions)

### EC1: Daemon 未运行

**场景**：Hook 脚本尝试调用 daemon API，但 daemon 未启动

**处理**：
```bash
# setup.sh 中的检查
check_daemon() {
  if ! pgrep -f "claudemem-daemon" > /dev/null; then
    log_info "Daemon not running, starting..."
    start_daemon
    sleep 2  # 等待 daemon 启动
  fi
}
```

**错误消息**：
```
❌ Error: Daemon not running on port 37778
💡 Run: claudemem-daemon --port 37778
```

### EC2: 存储文件损坏

**场景**：`~/.claude-mem/store.cmem` 文件损坏或格式不兼容

**处理**：
```rust
// 在 claudemem-store 中
let store = match MemStore::open(&path) {
    Ok(store) => store,
    Err(e) => {
        eprintln!("⚠️  Warning: Cannot open store: {}", e);
        eprintln!("💡 Creating new store...");
        MemStore::create(&path)?
    }
};
```

**错误消息**：
```
⚠️  Warning: Store file corrupted
💡 Creating new store at ~/.claude-mem/store.cmem
```

### EC3: 二进制文件架构不匹配

**场景**：在 macOS Intel 上运行 ARM 二进制文件

**处理**：
```bash
# setup.sh 中的架构检查
check_architecture() {
  local binary="$CLAUDE_PLUGIN_ROOT/bin/claudemem-mcp"
  local expected=$(uname -m)

  if [[ "$expected" == "arm64" ]]; then
    if file "$binary" | grep -q "x86_64"; then
      log_error "Architecture mismatch: running ARM binary on Intel Mac"
      log_error "Please download the correct binary for your platform"
      exit 1
    fi
  fi
}
```

**错误消息**：
```
❌ Error: Architecture mismatch
💡 Download: https://github.com/yourusername/claudemem-rust/releases
```

### EC4: 端口冲突

**场景**：端口 37778 已被其他进程占用

**处理**：
```bash
check_port() {
  if lsof -i :37778 > /dev/null 2>&1; then
    log_warn "Port 37778 already in use"
    log_warn "Attempting to use existing daemon..."
  fi
}
```

**错误消息**：
```
⚠️  Warning: Port 37778 already in use
💡 If not claudemem-daemon, run: lsof -i :37778
```

### EC5: 权限不足

**场景**：无法写入 `~/.claude-mem/` 目录

**处理**：
```bash
check_permissions() {
  local config_dir="$HOME/.claude-mem"
  if [[ ! -d "$config_dir" ]]; then
    mkdir -p "$config_dir" || {
      log_error "Cannot create config directory: $config_dir"
      exit 1
    }
  fi

  if [[ ! -w "$config_dir" ]]; then
    log_error "No write permission: $config_dir"
    exit 1
  fi
}
```

**错误消息**：
```
❌ Error: No write permission: ~/.claude-mem
💡 Run: chmod u+w ~/.claude-mem
```

### EC6: MCP 协议版本不匹配

**场景**：Claude Code 使用不同版本的 MCP 协议

**处理**：
```rust
// 在 claudemem-mcp 中
fn handle_initialize(params: InitParams) -> Result<InitResult, McpError> {
    if params.protocol_version != "2025-03-26" {
        return Err(McpError::ProtocolVersion {
            expected: "2025-03-26".to_string(),
            got: params.protocol_version,
        });
    }
    // ...
}
```

**错误消息**：
```
❌ Error: MCP protocol version mismatch
💡 Expected: 2025-03-26, Got: 2024-xx-xx
💡 Update: /plugin update claudemem-rust
```

## 非功能性需求 (Non-Functional Requirements)

### NFR1: 性能

- **MCP 服务器启动时间**：< 100ms（相比 TypeScript 的 500ms）
- **Hook 脚本执行时间**：< 200ms（相比 TypeScript 的 1s）
- **内存占用**：< 30MB（相比 TypeScript 的 200MB）
- **二进制大小**：< 5MB（相比 TypeScript 的 50MB bundle）

### NFR2: 安全性

- **二进制签名**：发布到 GitHub Releases 时应签名
- **权限检查**：脚本应验证文件权限
- **输入验证**：所有 JSON 输入应验证格式
- **错误消息**：不应暴露敏感信息（路径、令牌等）

### NFR3: 兼容性

- **Claude Code 版本**：≥ 1.0.0
- **操作系统**：macOS 12+, Ubuntu 20.04+, Windows 10+
- **架构**：ARM64, x86_64
- **Rust 版本**：≥ 1.70.0（用于从源码构建）

### NFR4: 可维护性

- **日志记录**：所有操作应记录到日志文件
- **配置外部化**：配置应通过环境变量或配置文件
- **错误处理**：所有错误应明确且可操作
- **文档更新**：安装文档应与代码同步更新

## 范围外 (Out of Scope)

本规范不涉及以下内容：

1. **UI 组件实现**：Web viewer (`ui/viewer.html`) 的详细实现
2. **高级 Hook 类型**：`UserPromptSubmit`, `PreToolUse` 等复杂 hook
3. **自定义模式**：除了 `code.json` 和 `code--zh.json` 之外的其他本地化模式
4. **Marketplace 发布**：如何将插件发布到公共 marketplace
5. **持续集成**：GitHub Actions 工作流配置
6. **性能测试**：详细的基准测试和性能分析
7. **数据迁移**：从 TypeScript 版本迁移数据到 Rust 版本

## 实施策略 (Implementation Strategy)

根据之前的插件架构分析（`mem-1770643532-aa17`），推荐采用 **Strategy 1: Pure Rust Plugin**：

### Phase 1: 核心功能（P0 - 必须完成）

1. **添加 stdio 模式到 claudemem-mcp**
   - 修改 `claudemem-mcp/src/main.rs` 支持 `--mode stdio` 参数
   - 实现 JSON-RPC via stdin/stdout

2. **创建预编译二进制包**
   - 为 5 个平台构建二进制文件
   - 打包到 `.claude-plugin/bin/` 目录

3. **修复 Hook 脚本路径**
   - 更新 `hooks.json` 引用 `${CLAUDE_PLUGIN_ROOT}/scripts/`
   - 确保 wrapper 脚本可执行

### Phase 2: 集成和测试（P1 - 应该完成）

1. **更新 MCP 配置**
   - 修改 `.mcp.json` 使用 stdio 模式
   - 添加 `--daemon-url` 参数

2. **完善 setup.sh 脚本**
   - 添加 daemon 启动检查
   - 添加架构验证
   - 添加权限检查

3. **集成测试**
   - 运行 `.claude-plugin/test-integration.sh`
   - 验证所有 41 个测试通过

### Phase 3: 文档和优化（P2 - 可以延后）

1. **更新安装文档**
   - 添加中文安装指南
   - 添加故障排查章节

2. **清理无用文件**
   - 移除 3.5MB TypeScript 代码
   - 移除未使用的依赖

3. **添加更多本地化模式**
   - 实现 10 个核心语言的 `code--*.json` 文件

## 时间估算

- **Phase 1**（P0）：2-3 天
  - 添加 stdio 模式：4-6 小时
  - 构建多平台二进制：2-3 小时
  - 修复 hook 脚本：2-3 小时

- **Phase 2**（P1）：1-2 天
  - 更新配置文件：1-2 小时
  - 完善 setup.sh：2-3 小时
  - 集成测试：2-4 小时

- **Phase 3**（P2）：2-3 天
  - 文档编写：4-6 小时
  - 清理和优化：2-3 小时
  - 本地化支持：6-10 小时

**总计**：5-8 天（取决于 P2 任务的优先级）

## 参考资料

1. **Claude Code 官方文档**：https://docs.claude.com/en/docs/claude-code/plugins
2. **TypeScript claude-mem**：`../claude-mem/plugin/`
3. **插件架构分析**：`.ralph/agent/plugin-architecture-analysis.md`
4. **集成测试报告**：`.ralph/agent/comprehensive-integration-test-report.md`
5. **MCP 协议规范**：https://spec.modelcontextprotocol.io/

## 变更历史

- **2026-02-09**：初始版本创建（基于全面代码分析和架构评估）
- **待添加**：实施反馈和实际测试结果

---

**规范状态**：✅ Ready for Implementation

**下一步**：将此规范提交给 Spec Critic 进行审查，确认完整性和可实施性。
