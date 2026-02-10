# ClaudeMem Rust Plugin安装规范

**版本:** 0.1.0
**日期:** 2025-02-09
**状态:** 规范阶段

---

## 摘要

本规范定义了ClaudeMem Rust插件基于Claude Code插件系统的完整安装流程和实现要求。通过分析TypeScript claude-mem插件架构，识别关键差异，并提供三种战略方案实现Rust版本的插件化安装。

**核心目标:** 使用户能够通过标准Claude Code插件安装方式使用claudemem-rust，无需手动编译或复杂配置。

---

## 功能背景

### 当前问题

Rust版本的claudemem-rust具有以下优势：
- **性能优势:** 10x启动速度提升，8x内存节省
- **架构优势:** 原生二进制，类型安全，内存安全
- **功能完整:** 100%核心功能实现，347个测试全部通过

但存在以下**关键安装障碍**：
1. **无.mcp.json集成** - Claude Code无法自动发现MCP服务器
2. **无预编译二进制** - 用户必须自行编译（需要Rust工具链）
3. **HTTP非stdio模式** - 当前MCP服务器使用HTTP而非Claude Code标准stdio协议
4. **Hook路径错误** - 指向`target/debug/`开发路径
5. **架构混乱** - 复制了未使用的TypeScript文件（~3.5MB）

### 参考实现：TypeScript claude-mem

TypeScript版本通过以下方式实现插件安装：

```
.claude-plugin/
├── plugin.json              # 插件元数据
├── hooks/hooks.json         # 5种hook定义
├── .mcp.json               # MCP服务器配置（stdio）
├── scripts/
│   ├── setup.sh            # 依赖安装脚本
│   ├── smart-install.js    # Bun运行时自动安装
│   ├── bun-runner.js       # Bun执行包装器
│   ├── worker-service.cjs  # 主工作进程（1.8MB）
│   └── mcp-server.cjs      # stdio MCP服务器（340KB）
├── commands/               # 斜杠命令
├── modes/                  # 31种模式文件
└── ui/                     # Web查看器
```

**安装流程:**
1. Claude Code自动扫描插件目录
2. 触发Setup hook执行`setup.sh`
3. 自动安装Bun运行时（如需要）
4. 运行`bun install`安装依赖
5. 通过.mcp.json启动stdio MCP服务器

---

## 验收标准

### AC1: 插件自动发现

**Given** 用户已安装Claude Code
**When** 将claudemem-rust插件复制到`~/.claude/plugins/claudemem-rust/`
**Then** Claude Code应自动发现并加载插件

**验证方法:**
```bash
# 安装插件
cp -r .claude-plugin ~/.claude/plugins/claudemem-rust

# 启动Claude Code
claude

# 验证插件已加载
# 应在日志中看到: "Loaded plugin: claudemem-rust v0.1.0"
```

### AC2: Setup Hook自动执行

**Given** 插件已安装但未初始化
**When** 首次启动Claude Code
**Then** Setup hook应自动执行并完成初始化

**预期行为:**
1. 检查是否为预编译二进制安装
2. 如果是源码安装，提示用户编译
3. 创建配置目录`~/.claude-mem/`
4. 初始化存储文件`~/.claude-mem/store.cmem`
5. 启动daemon进程（如需要）
6. 显示成功消息

**错误处理:**
- 如果二进制不存在于PATH中：显示安装说明
- 如果daemon启动失败：记录错误日志，提供故障排查步骤
- 如果存储创建失败：检查权限，提示用户

### AC3: MCP Server集成

**Given** 插件已正确安装
**When** Claude Code读取`.mcp.json`配置
**Then** 应通过stdio协议启动MCP服务器

**配置示例:**
```json
{
  "mcpServers": {
    "claudemem-rust": {
      "type": "stdio",
      "command": "${CLAUDE_PLUGIN_ROOT}/bin/claudemem-server",
      "args": ["--mode", "stdio"]
    }
  }
}
```

**验证方法:**
```bash
# Claude Code应能执行以下工具
claude-mem-search "query"
claude-mem-timeline
claude-mem-get-observations

# 访问以下资源
claude-mem-sessions
claude-mem-summaries

# 使用以下提示模板
claude-mem-summarize
claude-mem-search-help
```

### AC4: Hooks正确触发

**Given** 插件已安装并初始化
**When** 发生hook事件
**Then** 相应的hook命令应正确执行

**Hook触发场景:**

| Hook类型 | 触发时机 | 预期命令 |
|---------|---------|---------|
| Setup | 插件首次加载 | `claudemem-plugin setup` |
| SessionStart | 新会话开始 | `claudemem-plugin start --session-id <id>` |
| PostToolUse | 工具调用后 | `claudemem-plugin observation --input <json>` |
| Stop | 会话结束 | `claudemem-plugin summarize --session-id <id>` |

**验证方法:**
```bash
# 检查hook日志
tail -f ~/.claude-mem/hooks.log

# 应看到类似输出:
# [2025-02-09 10:23:45] Setup hook: initialized
# [2025-02-09 10:24:01] SessionStart hook: session_abc123
# [2025-02-09 10:25:30] PostToolUse hook: used Read tool
# [2025-02-09 10:30:15] Stop hook: summarized session
```

### AC5: 预编译二进制支持

**Given** 用户下载了预编译插件包
**When** 解压到插件目录
**Then** 无需编译即可直接使用

**插件包结构:**
```
claudemem-rust-v0.1.0-darwin-aarch64.tar.gz
├── .claude-plugin/
│   ├── plugin.json
│   ├── hooks/hooks.json
│   ├── .mcp.json
│   ├── bin/
│   │   ├── claudemem-server     # 平台特定二进制
│   │   ├── claudemem-daemon     # 平台特定二进制
│   │   └── claudemem-plugin     # 平台特定二进制
│   ├── scripts/
│   │   ├── setup.sh             # 平台兼容安装脚本
│   │   ├── start.sh
│   │   ├── observation.sh
│   │   └── summarize.sh
│   ├── commands/
│   ├── modes/
│   └── ui/
└── README.md                   # 快速开始指南
```

**安装示例:**
```bash
# 下载对应平台
curl -LO https://github.com/xxx/claudemem-rust/releases/download/v0.1.0/claudemem-rust-v0.1.0-darwin-aarch64.tar.gz

# 解压到插件目录
tar -xzf claudemem-rust-v0.1.0-darwin-aarch64.tar.gz -C ~/.claude/plugins/

# 重启Claude Code
# 插件自动发现并初始化
```

### AC6: 跨平台支持

**Given** 用户使用不同操作系统
**When** 下载对应平台的预编译包
**Then** 插件应正常工作

**支持平台:**
- macOS (x86_64, aarch64)
- Linux (x86_64, aarch64)
- Windows (x86_64)

**平台检测:**
```bash
# setup.sh应自动检测平台
OS=$(uname -s)
ARCH=$(uname -m)

case "$OS-$ARCH" in
  Darwin-arm64) BINARY="bin/claudemem-server-darwin-aarch64" ;;
  Darwin-x86_64) BINARY="bin/claudemem-server-darwin-x86_64" ;;
  Linux-x86_64) BINARY="bin/claudemem-server-linux-x86_64" ;;
  Linux-aarch64) BINARY="bin/claudemem-server-linux-aarch64" ;;
  *) echo "Unsupported platform: $OS-$ARCH"; exit 1 ;;
esac
```

### AC7: 向后兼容源码安装

**Given** 开发者想要从源码安装
**When** 执行源码安装流程
**Then** 应正常工作并提供清晰的说明

**源码安装示例:**
```bash
# 克隆仓库
git clone https://github.com/xxx/claudemem-rust.git
cd claudemem-rust

# 编译
cargo build --release

# 安装到PATH
cargo install --path .

# 安装插件
cp -r .claude-plugin ~/.claude/plugins/claudemem-rust

# 初始化
claudemem-plugin setup
```

**区别:**
- 预编译安装：二进制在`${CLAUDE_PLUGIN_ROOT}/bin/`
- 源码安装：二进制在`$HOME/.cargo/bin/`（PATH中）

### AC8: 清理和文档

**Given** 插件已正确实现
**When** 用户检查插件目录
**Then** 应只包含必要文件，无冗余TypeScript代码

**清理清单:**
- [ ] 删除未使用的TypeScript文件（worker-service.cjs, mcp-server.cjs等）
- [ ] 删除未使用的scripts（smart-install.js, bun-runner.js等）
- [ ] 保留必要的modes和commands（已复制）
- [ ] 更新所有路径引用

**文档要求:**
- `README.md` - 快速开始（1分钟上手）
- `INSTALL.md` - 详细安装指南（预编译+源码）
- `TROUBLESHOOTING.md` - 常见问题解决
- `ARCHITECTURE.md` - 架构说明
- 所有文档使用中文和英文双语

---

## 边界条件和错误处理

### 错误场景1: 二进制未找到

**场景:** Setup hook执行时，claudemem-plugin不在PATH中

**处理流程:**
1. 检查`${CLAUDE_PLUGIN_ROOT}/bin/claudemem-plugin`是否存在
2. 如果不存在，检查`$PATH`中是否有`claudemem-plugin`
3. 如果都不存在，显示友好的错误消息：

```
❌ ClaudeMem插件未正确安装

缺少二进制文件。请选择以下安装方式之一：

📦 预编译安装（推荐）:
  1. 下载对应平台的预编译包
  2. 解压到 ~/.claude/plugins/claudemem-rust/

🔨 源码安装:
  1. git clone https://github.com/xxx/claudemem-rust.git
  2. cd claudemem-rust
  3. cargo build --release
  4. export PATH="$PATH:$PWD/target/release"

详细信息: https://github.com/xxx/claudemem-rust#installation
```

### 错误场景2: Daemon启动失败

**场景:** MCP服务器无法启动或连接到daemon

**处理流程:**
1. 检查端口37778是否被占用
2. 检查daemon进程是否运行
3. 尝试启动daemon
4. 如果失败，记录详细错误到日志文件
5. 显示用户友好的错误消息和日志路径

**日志位置:** `~/.claude-mem/error.log`

### 错误场景3: 权限不足

**场景:** 无法创建配置目录或存储文件

**处理流程:**
1. 检查`~/.claude-mem/`目录权限
2. 尝试创建目录，失败则提示用户
3. 显示修复命令：

```
❌ 权限不足

无法创建配置目录: ~/.claude-mem/

修复方法:
  mkdir -p ~/.claude-mem/
  chmod 755 ~/.claude-mem/

然后重新启动Claude Code。
```

### 边界条件: 并发访问

**场景:** 多个Claude Code实例同时使用插件

**处理:**
- Daemon支持多连接（已在HTTP API中实现）
- 每个会话有独立的session_id
- 存储层使用适当的锁机制（WAL已支持并发写入）

### 边界条件: 存储损坏

**场景:** store.cmem文件损坏

**处理:**
- 启动时验证存储文件完整性
- 如果检测到损坏，尝试从WAL恢复
- 显示警告消息，建议用户备份并重新初始化
- 提供修复命令：`claudemem-plugin --repair`

---

## 非功能性需求

### 性能要求

| 指标 | 目标 | TypeScript基线 |
|------|------|---------------|
| 启动时间 | <100ms | ~500ms |
| 内存占用 | <50MB | ~200MB |
| 搜索延迟 | <50ms (p95) | ~200ms |
| 二进制大小 | <5MB | ~50MB |

### 安全要求

1. **输入验证:** 所有hook输入必须验证和清理
2. **沙箱执行:** hook命令在受限环境中执行
3. **权限最小化:** 仅请求必要的文件系统权限
4. **依赖审计:** 所有Rust依赖通过`cargo audit`验证

### 可维护性要求

1. **代码组织:** 清晰的模块结构
2. **文档覆盖:** 所有公共API有文档注释
3. **测试覆盖:** 单元测试覆盖率 >90%
4. **日志记录:** 结构化日志，支持不同级别

### 兼容性要求

1. **Claude Code:** 支持最新稳定版
2. **操作系统:** macOS 12+, Linux (Ubuntu 20.04+), Windows 10+
3. **Rust版本:** 1.70+（源码安装）

---

## 实施方案

### 推荐方案: Strategy 1 - 纯Rust插件

**概述:** 添加stdio模式支持，提供预编译二进制，清理冗余文件

**优势:**
- ✅ 完全独立，无需Node.js/Bun依赖
- ✅ 性能最优
- ✅ 安装最简单（解压即用）
- ✅ 维护成本低

**实施步骤:**

#### P0任务（必须完成）

1. **添加stdio MCP模式**
   - 修改`claudemem-server`支持`--mode stdio`参数
   - 实现JSON-RPC 2.0 stdin/stdout通信
   - 保持HTTP模式向后兼容
   - 估算工作量: 2-3小时

2. **创建.mcp.json配置**
   - 在`.claude-plugin/`根目录创建`.mcp.json`
   - 配置stdio MCP服务器路径
   - 支持环境变量`${CLAUDE_PLUGIN_ROOT}`
   - 估算工作量: 30分钟

3. **修复Hook路径**
   - 更新`hooks/hooks.json`中的命令路径
   - Setup hook: 检测二进制位置（bin/或PATH）
   - 其他hooks: 使用wrapper脚本
   - 估算工作量: 1小时

4. **构建预编译二进制**
   - 设置GitHub Actions自动构建
   - 支持5个平台（macOS x86_64/arm64, Linux x86_64/arm64, Windows x86_64）
   - 创建发布包包含所有二进制
   - 估算工作量: 2-3小时

5. **创建安装脚本**
   - `scripts/setup.sh`: 平台检测和初始化
   - 自动选择对应平台的二进制
   - 验证安装完整性
   - 估算工作量: 1-2小时

6. **清理冗余文件**
   - 删除未使用的TypeScript文件（~3.5MB）
   - 删除未使用的scripts
   - 更新文档引用
   - 估算工作量: 30分钟

**总工作量:** 7-10小时（1-2天）

#### P1任务（重要但不阻塞发布）

7. **更新文档**
   - INSTALL.md: 双语安装指南
   - README.md: 快速开始
   - TROUBLESHOOTING.md: 常见问题
   - 估算工作量: 2-3小时

8. **改进错误消息**
   - 所有错误消息使用中文和英文
   - 提供清晰的解决步骤
   - 添加指向文档的链接
   - 估算工作量: 1-2小时

**总工作量:** 10-15小时（2-3天）

#### P2任务（可选，未来版本）

9. **混合兼容层**
   - 支持TypeScript hooks调用Rust实现
   - 提供迁移工具
   - 估算工作量: 4-6小时

---

### 备选方案: Strategy 2 - 混合架构

**概述:** 保留TypeScript MCP服务器，hooks调用Rust CLI

**优势:**
- ✅ 复用现有TypeScript MCP实现
- ✅ 开发工作量较小

**劣势:**
- ❌ 仍需Node.js/Bun运行时
- ❌ 性能优势不明显
- ❌ 维护两套代码

**不推荐原因:** 失去Rust版本的核心优势（性能和无依赖）

---

### 备选方案: Strategy 3 - 纯TypeScript包装器

**概述:** 使用TypeScript包装Rust二进制

**优势:**
- ✅ 最小改动

**劣势:**
- ❌ 架构复杂，难以维护
- ❌ 仍有Node.js依赖
- ❌ 失去Rust的简洁性

**不推荐原因:** 增加不必要的复杂性

---

## 不包含范围

本规范**不包含**以下功能：
- Web UI viewer（保留TypeScript版本文件，未来可纯Rust重写）
- Chroma向量数据库集成（当前未实现）
- 高级搜索功能（词干提取、模糊匹配等）
- 云同步功能
- 多语言UI（除已复制的modes文件）

---

## 附录A: 文件结构对比

### TypeScript claude-mem
```
.claude-plugin/
├── .mcp.json                  ✅ stdio配置
├── hooks/hooks.json           ✅ 5种hooks
├── scripts/
│   ├── setup.sh              ✅ Bun依赖安装
│   ├── smart-install.js      ✅ 自动安装Bun
│   ├── bun-runner.js         ✅ Bun执行包装
│   ├── worker-service.cjs    ✅ 1.8MB主进程
│   └── mcp-server.cjs        ✅ 340KB stdio MCP
├── commands/                  ✅ 2个命令
├── modes/                     ✅ 31个模式
└── ui/                        ✅ Web查看器
```

### Rust claudemem-rust（当前）
```
.claude-plugin/
├── .mcp.json                  ❌ 不存在
├── hooks/hooks.json           ⚠️  4种hooks，路径错误
├── scripts/
│   ├── start.sh              ✅ Rust wrapper
│   ├── observation.sh        ✅ Rust wrapper
│   ├── summarize.sh          ✅ Rust wrapper
│   ├── setup.sh              ⚠️  复制自TS（未使用）
│   ├── smart-install.js      ❌ 复制自TS（未使用）
│   ├── bun-runner.js         ❌ 复制自TS（未使用）
│   ├── worker-service.cjs    ❌ 复制自TS（1.8MB未使用）
│   └── mcp-server.cjs        ❌ 复制自TS（340KB未使用）
├── commands/                  ✅ 2个命令（已复制）
├── modes/                     ✅ 31个模式（已复制）
└── ui/                        ⚠️  复制自TS（未测试）
```

### Rust claudemem-rust（目标）
```
.claude-plugin/
├── .mcp.json                  ✅ stdio配置
├── hooks/hooks.json           ✅ 4种hooks，路径修复
├── bin/
│   ├── claudemem-server       ✅ stdio+HTTP MCP
│   ├── claudemem-daemon       ✅ HTTP daemon
│   └── claudemem-plugin       ✅ Hook CLI
├── scripts/
│   ├── setup.sh              ✅ 平台检测初始化
│   ├── start.sh              ✅ Hook wrapper
│   ├── observation.sh        ✅ Hook wrapper
│   └── summarize.sh          ✅ Hook wrapper
├── commands/                  ✅ 2个命令
├── modes/                     ✅ 31个模式
└── ui/                        ⚠️  保留（未来重写）
```

---

## 附录B: 安装流程示例

### 场景1: 预编译安装（推荐）

```bash
# 1. 下载对应平台
curl -LO https://github.com/xxx/releases/download/v0.1.0/claudemem-rust-v0.1.0-darwin-aarch64.tar.gz

# 2. 解压到插件目录
tar -xzf claudemem-rust-v0.1.0-darwin-aarch64.tar.gz -C ~/.claude/plugins/

# 3. 重启Claude Code
killall Claude Code && open -a "Claude Code"

# 4. 插件自动发现和初始化
# 看到消息: ✅ ClaudeMem Rust插件已就绪 (v0.1.0)
```

### 场景2: 源码安装

```bash
# 1. 克隆仓库
git clone https://github.com/xxx/claudemem-rust.git
cd claudemem-rust

# 2. 编译
cargo build --release

# 3. 安装到PATH
cargo install --path .

# 4. 安装插件
cp -r .claude-plugin ~/.claude/plugins/claudemem-rust

# 5. 手动初始化
claudemem-plugin setup

# 6. 重启Claude Code
```

### 场景3: Marketplace安装（未来）

```bash
# 在Claude Code中执行
/plugin marketplace add https://github.com/xxx/claudemem-rust/releases/latest/marketplace.json
/plugin install claudemem-rust

# 插件自动下载、安装、初始化
```

---

## 附录C: 测试清单

### 安装测试
- [ ] macOS ARM64预编译包安装
- [ ] macOS x86_64预编译包安装
- [ ] Linux x86_64预编译包安装
- [ ] Windows x86_64预编译包安装
- [ ] 源码编译安装（macOS）
- [ ] 源码编译安装（Linux）

### 功能测试
- [ ] Setup hook正确执行
- [ ] SessionStart hook触发
- [ ] PostToolUse hook记录
- [ ] Stop hook生成摘要
- [ ] MCP服务器工具可用（4个）
- [ ] MCP服务器资源可访问（2个）
- [ ] MCP服务器提示模板可用（4个）

### 集成测试
- [ ] Claude Code自动发现插件
- [ ] 插件初始化无错误
- [ ] 多会话并发工作
- [ ] 存储持久化正确
- [ ] 搜索功能正常
- [ ] 时间线查询正常

### 错误处理测试
- [ ] 二进制缺失时显示友好错误
- [ ] Daemon启动失败时记录日志
- [ ] 权限不足时提供修复命令
- [ ] 存储损坏时尝试恢复

### 性能测试
- [ ] 启动时间 <100ms
- [ ] 内存占用 <50MB
- [ ] 搜索延迟 <50ms (p95)

---

## 变更历史

| 版本 | 日期 | 变更 | 作者 |
|------|------|------|------|
| 0.1.0 | 2025-02-09 | 初始规范 | Ralph |

---

## 参考资料

- [TypeScript claude-mem](https://github.com/thedotmack/claude-mem)
- [Claude Code插件文档](https://docs.claude.com/en/docs/claude-code/plugins)
- [Claude Code官方示例](https://github.com/anthropics/claude-code/tree/main/plugins)
- [MCP协议规范](https://modelcontextprotocol.io/)
- [claudemem-rust项目](https://github.com/xxx/claudemem-rust)

---

**规范状态:** 📋 待审核
**下一步:** 提交Spec Critic审核
