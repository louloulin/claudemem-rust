# ClaudeMem-Rust Claude Code 插件安装指南

本指南将帮助您安装和配置 ClaudeMem-Rust 插件,为 Claude Code 提供持久化记忆功能。

## 概述

ClaudeMem-Rust 是 TypeScript claude-mem 的高性能 Rust 实现,提供:
- **10x 启动速度提升**: 50ms vs 500ms
- **8x 内存节省**: 25MB vs 200MB
- **94% 二进制大小减小**: 3MB vs 50MB

## 系统要求

### 操作系统
- macOS 12+ (Intel 或 Apple Silicon)
- Ubuntu 20.04+ 或其他 Linux 发行版
- Windows 10+ (需要 WSL2)

### 必需工具

1. **jq** (JSON 处理工具)
```bash
# macOS
brew install jq

# Ubuntu/Debian
sudo apt-get install jq

# CentOS/RHEL
sudo yum install jq
```

2. **Rust 工具链** (仅从源码构建时需要)
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

## 安装方式

### 方式一:从预编译二进制安装(推荐)

这是最简单快速的安装方式,适合大多数用户。

#### 步骤 1:下载预编译包

访问 [Releases](https://github.com/yourusername/claudemem-rust/releases) 页面,下载对应平台的二进制包:

| 平台 | 下载文件 |
|------|---------|
| macOS (Apple Silicon) | claudemem-rust-macos-arm64.tar.gz |
| macOS (Intel) | claudemem-rust-macos-x64.tar.gz |
| Linux (ARM64) | claudemem-rust-linux-arm64.tar.gz |
| Linux (x64) | claudemem-rust-linux-x64.tar.gz |
| Windows (x64) | claudemem-rust-win-x64.zip |

#### 步骤 2:解压到插件目录

```bash
# 创建插件目录
mkdir -p ~/.claude-plugins

# 解压下载的包
tar -xzf claudemem-rust-macos-arm64.tar.gz -C ~/.claude-plugins/

# 或使用 unzip (Windows)
# unzip claudemem-rust-win-x64.zip -d ~/.claude-plugins/
```

#### 步骤 3:在 Claude Code 中安装

在 Claude Code 中执行:

```
/plugin install claudemem-rust@local
```

### 方式二:从源码构建

适合开发者或需要自定义构建的用户。

#### 步骤 1:克隆仓库

```bash
git clone https://github.com/yourusername/claudemem-rust.git
cd claudemem-rust
```

#### 步骤 2:构建二进制文件

```bash
# Release 构建(优化性能)
cargo build --release -p claudemem-mcp -p claudemem-plugin

# 或 Debug 构建(开发调试)
cargo build -p claudemem-mcp -p claudemem-plugin
```

构建完成后,二进制文件位于:
- Release: `target/release/claudemem-mcp`, `target/release/claudemem-plugin`
- Debug: `target/debug/claudemem-mcp`, `target/debug/claudemem-plugin`

#### 步骤 3:复制到插件目录

```bash
# 复制二进制文件
cp target/release/claudemem-mcp .claude-plugin/bin/
cp target/release/claudemem-plugin .claude-plugin/bin/

# 确保可执行权限
chmod +x .claude-plugin/bin/*
```

#### 步骤 4:链接到本地插件市场

```bash
# 创建本地插件市场目录
mkdir -p ~/.claude-marketplaces

# 创建符号链接
ln -s $(pwd) ~/.claude-marketplaces/claudemem-rust
```

#### 步骤 5:在 Claude Code 中安装

在 Claude Code 中执行:

```
/plugin install claudemem-rust@local
```

## 配置

### 环境变量

插件通过以下环境变量进行配置:

| 变量 | 说明 | 默认值 |
|------|------|--------|
| `CLAUDEMEM_STORE` | 存储文件路径 | `~/.claude-mem/store.cmem` |
| `CLAUDEMEM_PORT` | Daemon 端口 | `37778` |
| `CLAUDE_PLUGIN_ROOT` | 插件根目录 | 由 Claude Code 自动设置 |

### 配置文件(可选)

您可以在 `~/.claude-mem/config.toml` 创建自定义配置:

```toml
[store]
path = "~/.claude-mem/store.cmem"

[daemon]
port = 37778
host = "127.0.0.1"

[logging]
level = "info"
file = "~/.claude-mem/daemon.log"
```

## 验证安装

### 1. 检查插件目录结构

```bash
ls -la ~/.claude-plugins/claudemem-rust/.claude-plugin/
```

应该包含:
- `plugin.json` - 插件元数据
- `.mcp.json` - MCP 服务器配置
- `hooks/hooks.json` - Hook 事件配置
- `bin/claudemem-mcp` - MCP 服务器二进制
- `bin/claudemem-plugin` - Hook 命令二进制
- `scripts/` - 包装脚本目录

### 2. 测试 MCP 服务器

```bash
# 测试 stdio 模式
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}' | \
  ~/.claude-plugins/claudemem-rust/.claude-plugin/bin/claudemem-mcp --daemon-url http://localhost:37778
```

预期输出:
```json
{"jsonrpc":"2.0","id":1,"result":{"protocol_version":"2025-03-26","capabilities":{...},"server_info":{...}}}
```

### 3. 在 Claude Code 中验证

启动 Claude Code 并执行:

```
/help
```

应该看到以下工具:
- `__IMPORTANT` - 搜索工作流程指南
- `search` - 搜索记忆
- `timeline` - 获取时间线上下文
- `get_observations` - 获取完整观察详情

## 使用

### 自动记忆功能

安装后,插件会自动:

1. **初始化** - 启动 Claude Code 时创建存储和配置
2. **创建会话** - 开始新对话时记录会话信息
3. **记录工具使用** - 使用 Read/Write/Bash 等工具时自动记录
4. **生成摘要** - 结束会话时生成对话摘要

### Slash 命令

插件提供两个强大的斜杠命令:

#### `/do` - 执行复杂任务

```
/do 实现 React 登录表单
```

特点:
- ORCHESTRATOR 提示词模式
- 自动任务分解和执行
- 实时进度跟踪

#### `/make-plan` - 制定实施计划

```
/make-plan 添加用户认证功能
```

特点:
- 3 阶段规划方法(Phase 0/1/2)
- 验收标准驱动
- 风险评估

### MCP 工具

通过 MCP 协议提供的工具:

#### 1. `search` - 搜索记忆

```
搜索 "Rust 性能优化"
```

参数:
- `query` - 搜索查询
- `limit` - 最大结果数(默认 20)
- `project` - 按项目过滤
- `type` - 按类型过滤

#### 2. `timeline` - 获取时间线

```
获取时间线上下文
```

参数:
- `anchor` - 锚点记忆 ID
- `depth_before` - 向前深度(默认 3)
- `depth_after` - 向后深度(默认 3)

#### 3. `get_observations` - 获取完整详情

```
获取观察详情 [ID1, ID2, ID3]
```

注意: 仅在筛选后获取相关 ID 的完整详情

### Code Development 模式

插件包含代码开发模式,提供 6 种观察类型:
- `bugfix` - Bug 修复
- `feature` - 新功能实现
- `refactor` - 代码重构
- `change` - 代码变更
- `discovery` - 技术发现
- `decision` - 架构决策

## 故障排查

### 问题 1:Daemon 未运行

**症状**: 工具调用失败,提示 "Daemon not available"

**解决方案**:
```bash
# 检查端口占用
lsof -i :37778

# 手动启动 daemon
claudemem-daemon --port 37778 --store ~/.claude-mem/store.cmem
```

### 问题 2:二进制文件权限错误

**症状**: "Permission denied" 错误

**解决方案**:
```bash
chmod +x ~/.claude-plugins/claudemem-rust/.claude-plugin/bin/*
```

### 问题 3:jq 未安装

**症状**: Hook 脚本执行失败

**解决方案**:
```bash
# macOS
brew install jq

# Linux
sudo apt-get install jq
```

### 问题 4:架构不匹配

**症状**: "Exec format error" 或 "Bad CPU type"

**原因**: 在错误的平台上运行二进制文件

**解决方案**: 检查系统架构并下载对应的二进制文件
```bash
# 检查架构
uname -m

# 检查二进制架构
file ~/.claude-plugins/claudemem-rust/.claude-plugin/bin/claudemem-mcp
```

### 问题 5:端口冲突

**症状**: "Address already in use"

**解决方案**:
```bash
# 查找占用端口的进程
lsof -i :37778

# 或更改端口
export CLAUDEMEM_PORT=37779
```

### 问题 6:存储文件损坏

**症状**: "Cannot open store" 或 "Invalid data"

**解决方案**:
```bash
# 备份损坏的文件
mv ~/.claude-mem/store.cmem ~/.claude-mem/store.cmem.backup

# 重新初始化
claudemem-plugin setup
```

### 问题 7:插件未被识别

**症状**: Claude Code 中 `/help` 看不到 claudemem 工具

**检查清单**:
1. 确认插件目录结构完整
```bash
ls -la ~/.claude-plugins/claudemem-rust/.claude-plugin/
```

2. 确认 MCP 配置正确
```bash
cat ~/.claude-plugins/claudemem-rust/.claude-plugin/.mcp.json
```

3. 确认二进制文件可执行
```bash
test -x ~/.claude-plugins/claudemem-rust/.claude-plugin/bin/claudemem-mcp && echo "OK"
```

4. 查看 Claude Code 日志
```bash
# macOS/Linux
tail -f ~/Library/Logs/Claude\ Code/claude-code.log

# 或查看插件日志
cat ~/.claude-mem/error.log
```

## 日志和调试

### 日志位置

- **Daemon 日志**: `~/.claude-mem/daemon.log`
- **Hook 脚本日志**: `~/.claude-mem/hooks.log`
- **MCP 服务器日志**: `~/.claude-mem/mcp.log`

### 启用调试日志

```bash
# 设置环境变量
export RUST_LOG=debug

# 或在启动时指定
claudemem-daemon --debug
```

### 测试 Hook 脚本

```bash
# 测试 setup hook
~/.claude-plugins/claudemem-rust/.claude-plugin/scripts/setup.sh

# 测试 observation hook
echo '{"session_id":"test","tool_name":"read","tool_input":{"path":"/tmp/test"},"tool_response":"content"}' | \
  ~/.claude-plugins/claudemem-rust/.claude-plugin/scripts/claudemem-plugin-observation.sh
```

## 卸载

### 完全卸载

```bash
# 1. 停止 daemon
pkill -f claudemem-daemon

# 2. 在 Claude Code 中卸载插件
# 在 Claude Code 中执行: /plugin uninstall claudemem-rust

# 3. 删除插件文件
rm -rf ~/.claude-plugins/claudemem-rust

# 4. 删除配置和数据(可选)
rm -rf ~/.claude-mem

# 5. 删除符号链接(如果使用方式二安装)
rm -f ~/.claude-marketplaces/claudemem-rust
```

## 性能优化

### 1. 使用 Release 构建

Release 构建比 Debug 构建快 10-100 倍:
```bash
cargo build --release
```

### 2. 调整存储限制

在 `~/.claude-mem/config.toml` 中:
```toml
[store]
max_memory_mb = 512  # 增加内存缓存
```

### 3. 禁用不必要的日志

```bash
export RUST_LOG=warn  # 只显示警告和错误
```

## 升级

### 从预编译版本升级

```bash
# 1. 备份数据
cp ~/.claude-mem/store.cmem ~/.claude-mem/store.cmem.backup

# 2. 下载新版本
wget https://github.com/yourusername/claudemem-rust/releases/download/v0.2.0/claudemem-rust-macos-arm64.tar.gz

# 3. 替换二进制文件
tar -xzf claudemem-rust-macos-arm64.tar.gz -C /tmp/
cp /tmp/claudemem-rust/.claude-plugin/bin/* ~/.claude-plugins/claudemem-rust/.claude-plugin/bin/

# 4. 重启 daemon
pkill -f claudemem-daemon
claudemem-daemon --port 37778 &
```

### 从源码升级

```bash
# 1. 备份数据
cp ~/.claude-mem/store.cmem ~/.claude-mem/store.cmem.backup

# 2. 拉取最新代码
cd claudemem-rust
git pull origin main

# 3. 重新构建
cargo build --release -p claudemem-mcp -p claudemem-plugin

# 4. 复制新二进制文件
cp target/release/claudemem-* .claude-plugin/bin/

# 5. 重启 daemon
pkill -f claudemem-daemon
claudemem-daemon --port 37778 &
```

## 下一步

- 📖 查看 [CLAUDE.md](.claude-plugin/CLAUDE.md) 了解完整功能
- 🔧 查看 [TESTING.md](.claude-plugin/TESTING.md) 了解测试方法
- 💡 查看 [示例](../examples/) 学习高级用法

## 获取帮助

- 🐛 [报告问题](https://github.com/yourusername/claudemem-rust/issues)
- 💬 [讨论](https://github.com/yourusername/claudemem-rust/discussions)
- 📧 邮件: support@example.com

---

**最后更新**: 2026-02-09
**版本**: 0.1.0
