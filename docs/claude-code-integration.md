# Claude Code MCP 插件集成指南

**版本**: v0.1.0
**更新时间**: 2026-02-07
**状态**: ✅ 生产就绪

## 目录

- [快速开始](#快速开始)
- [什么是MCP插件](#什么是mcp插件)
- [安装claudemem-mcp](#安装claudemem-mcp)
- [配置Claude Code](#配置claude-code)
- [使用示例](#使用示例)
- [MCP API参考](#mcp-api参考)
- [高级配置](#高级配置)
- [故障排查](#故障排查)

---

## 快速开始

### 30秒快速配置

```bash
# 1. 构建MCP服务器
cd claudemem-rust
cargo build --release --package claudemem-mcp

# 2. 创建Claude Code配置目录
mkdir -p ~/.claude-code

# 3. 配置MCP插件
cat > ~/.claude-code/mcp_servers.json << 'EOF'
{
  "mcpServers": {
    "claudemem": {
      "command": "/path/to/claudemem-rust/target/release/claudemem-mcp",
      "args": ["--store", "~/.claude-mem/store.cmem"]
    }
  }
}
EOF

# 4. 创建存储
./target/release/claudemem-cli create ~/.claude-mem/store.cmem

# 5. 重启Claude Code
# Claude Code将自动加载claudemem插件
```

**验证安装**:
```
在Claude Code中输入: "查看我的会话列表"
如果Claude能够访问你的存储,说明配置成功! ✅
```

---

## 什么是MCP插件

### MCP (Model Context Protocol) 简介

MCP是一个开放协议,允许AI助手(如Claude)通过标准化接口访问外部工具和资源。

**核心概念**:
- **Tools**: 可被Claude调用的函数(如搜索,时间线查询)
- **Resources**: 数据源(如会话列表,摘要列表)
- **Prompts**: 预定义的提示模板

**为什么使用MCP**:
- ✅ 标准化接口,无需自定义集成代码
- ✅ 自动发现,Claude能动态了解可用功能
- ✅ 安全隔离,插件独立运行
- ✅ 跨平台支持

### claudemem-mcp功能概览

**4个Tools**:
1. `__IMPORTANT` - 获取重要注意事项(系统要求)
2. `search` - 混合搜索(关键词+语义+时间)
3. `timeline` - 时间线查询
4. `get_observations` - 获取观察记录

**2个Resources**:
1. `sessions:///` - 会话列表
2. `summaries:///` - 摘要列表

**4个Prompts**:
1. `summarize` - 会话摘要生成
2. `search-help` - 搜索帮助
3. `session-context` - 会话上下文注入
4. `code-analysis` - 代码分析模式

---

## 安装claudemem-mcp

### 从源码构建

```bash
# 克隆仓库
git clone https://github.com/your-org/claudemem-rust.git
cd claudemem-rust

# 构建MCP服务器
cargo build --release --package claudemem-mcp

# 二进制文件位置
./target/release/claudemem-mcp
```

**验证构建**:
```bash
./target/release/claudemem-mcp --version
# 输出: claudemem-mcp 0.1.0
```

### 系统要求

- **操作系统**: Linux, macOS, Windows
- **Rust版本**: 1.75+ (构建时)
- **运行时**: 无需Rust环境,仅二进制文件
- **磁盘空间**: ~10MB (二进制) + 存储空间

---

## 配置Claude Code

### 配置文件位置

**macOS/Linux**: `~/.claude-code/mcp_servers.json`
**Windows**: `%APPDATA%\claude-code\mcp_servers.json`

### 基础配置

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/absolute/path/to/claudemem-mcp",
      "args": [
        "--store", "/path/to/store.cmem",
        "--log-level", "info"
      ],
      "env": {
        "CLAUDEMEM_LOG": "info"
      }
    }
  }
}
```

**配置参数说明**:

| 参数 | 类型 | 必需 | 说明 |
|------|------|------|------|
| `command` | string | ✅ | MCP服务器二进制绝对路径 |
| `args` | array[string] | ❌ | 命令行参数 |
| `args[].--store` | string | ✅ | 存储文件路径(.cmem) |
| `args[].--log-level` | string | ❌ | 日志级别: error\|warn\|info\|debug |
| `env` | object | ❌ | 环境变量 |

### 高级配置示例

**多存储支持**:
```json
{
  "mcpServers": {
    "claudemem-work": {
      "command": "/usr/local/bin/claudemem-mcp",
      "args": ["--store", "~/work-memories.cmem"]
    },
    "claudemem-personal": {
      "command": "/usr/local/bin/claudemem-mcp",
      "args": ["--store", "~/personal-memories.cmem"]
    }
  }
}
```

**带环境变量的配置**:
```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/usr/local/bin/claudemem-mcp",
      "args": ["--store", "~/.claude-mem/store.cmem"],
      "env": {
        "CLAUDEMEM_LOG": "debug",
        "CLAUDEMEM_STORE_MAX_SIZE": "1GB",
        "CLAUDEMEM_INDEX_TYPE": "tantivy"
      }
    }
  }
}
```

### 创建存储

```bash
# 创建新存储
claudemem-cli create ~/.claude-mem/store.cmem

# 指定存储大小限制
claudemem-cli create ~/.claude-mem/store.cmem --max-size 1GB

# 查看存储信息
claudemem-cli info ~/.claude-mem/store.cmem
```

---

## 使用示例

### 示例1: 搜索过去的代码决策

**在Claude Code中对话**:
```
你: 搜索我之前关于"错误处理策略"的讨论
Claude: [使用search工具] 找到3条相关记录:
  1. 2026-02-06: "决定使用Result<T, E>而不是异常处理"
  2. 2026-02-05: "讨论了Option vs Result的使用场景"
  3. 2026-02-04: "记录了自定义错误类型的最佳实践"
```

### 示例2: 查看项目会话历史

```
你: 显示我最近的所有会话
Claude: [访问sessions://资源] 你有5个会话:
  1. "refactor-auth" (2026-02-07, 15条观察)
  2. "add-testing" (2026-02-06, 8条观察)
  3. "api-design" (2026-02-05, 12条观察)
  ...
```

### 示例3: 生成会话摘要

```
你: 为"refactor-auth"会话生成摘要
Claude: [使用summarize提示模板] 正在分析会话...

摘要:
- 重构了认证中间件,从基于token改为session-based
- 解决了3个并发安全问题
- 新增测试覆盖率达到95%
```

### 示例4: 时间线查询

```
你: 显示昨天我做的所有更改
Claude: [使用timeline工具] 2026-02-06的活动:
  10:30 - 开始重构认证模块
  14:20 - 完成单元测试编写
  16:45 - 修复了并发bug
  18:00 - 代码审查通过
```

### 示例5: 代码分析模式

```
你: 进入代码分析模式,分析当前函数
Claude: [使用code-analysis提示] 正在调用code-analysis工具...

[分析结果]
函数: authenticate_user
复杂度: O(1)
优点: 清晰的错误处理
建议: 可以添加缓存层优化性能
```

---

## MCP API参考

### Tools API

#### 1. __IMPORTANT

获取系统重要注意事项和最佳实践。

**调用**:
```json
{
  "name": "__IMPORTANT",
  "arguments": {}
}
```

**响应**:
```json
{
  "content": [
    {
      "type": "text",
      "text": "### 系统要求\n\n1. 存储文件路径必须存在\n2. 建议定期备份.cmem文件\n3..."
    }
  ]
}
```

#### 2. search

混合搜索:结合关键词、语义相似度和时间。

**参数**:
```json
{
  "query": "错误处理策略",
  "limit": 10,
  "session_id": "sess-123",  // 可选,限定会话
  "start_time": "2026-02-01T00:00:00Z",  // 可选,开始时间
  "end_time": "2026-02-07T23:59:59Z"  // 可选,结束时间
}
```

**响应**:
```json
{
  "content": [
    {
      "type": "text",
      "text": "找到3条结果:\n1. [sess-456] 决定使用Result<T, E>..."
    }
  ]
}
```

#### 3. timeline

时间线查询:获取按时间排序的观察记录。

**参数**:
```json
{
  "session_id": "sess-123",
  "start_time": "2026-02-07T00:00:00Z",
  "end_time": "2026-02-07T23:59:59Z",
  "limit": 50
}
```

#### 4. get_observations

获取指定ID的观察记录详情。

**参数**:
```json
{
  "observation_ids": ["obs-1", "obs-2", "obs-3"]
}
```

### Resources API

#### sessions:///

列出所有会话或获取特定会话信息。

**URI格式**:
- `sessions:///` - 列出所有会话
- `sessions:///sess-123` - 获取会话详情

**响应**:
```json
{
  "contents": [
    {
      "uri": "sessions:///sess-123",
      "name": "refactor-auth",
      "description": "认证模块重构",
      "mimeType": "application/json"
    }
  ]
}
```

#### summaries:///

列出所有摘要或获取特定摘要内容。

**URI格式**:
- `summaries:///` - 列出所有摘要
- `summaries:///sum-456` - 获取摘要详情

### Prompts API

#### 1. summarize

生成会话摘要的提示模板。

**参数**:
```json
{
  "session_id": "sess-123",
  "focus": ["decisions", "changes"],  // 可选,关注点
  "detail_level": "brief"  // brief|standard|detailed
}
```

#### 2. search-help

搜索帮助和最佳实践。

#### 3. session-context

准备会话上下文用于注入。

#### 4. code-analysis

代码分析模式的特殊提示。

---

## 高级配置

### 性能优化

**1. 存储大小优化**:
```bash
# 创建压缩存储
claudemem-cli create store.cmem --compression-level 3

# 限制存储大小
claudemem-cli config store.cmem --max-size 500MB
```

**2. 索引优化**:
```bash
# 重建全文索引
claudemem-cli rebuild-index store.cmem --type fulltext

# 重建向量索引
claudemem-cli rebuild-index store.cmem --type vector
```

**3. 查询性能**:
```json
{
  "args": {
    "--cache-size": "100MB",  // 增加缓存
    "--index-ram-budget": "256MB"  // 索引内存预算
  }
}
```

### 安全配置

**1. 存储加密** (未来版本):
```bash
claudemem-cli create store.cmem --encryption aes256
```

**2. 访问控制** (未来版本):
```json
{
  "args": {
    "--read-only": "true",  // 只读模式
    "--allowed-sessions": "sess-123,sess-456"  // 白名单
  }
}
```

### 日志和调试

**启用调试日志**:
```json
{
  "args": ["--log-level", "debug"],
  "env": {
    "CLAUDEMEM_LOG": "debug",
    "RUST_LOG": "claudemem_mcp=debug"
  }
}
```

**日志位置**:
- **macOS/Linux**: `~/Library/Logs/claudemem-mcp/`
- **Windows**: `%APPDATA%\claudemem-mcp\logs\`

---

## 故障排查

### 常见问题

#### Q1: Claude Code无法识别claudemem插件

**症状**: Claude Code提示"无法连接到MCP服务器"

**解决方案**:
1. 检查配置文件路径是否正确
   ```bash
   cat ~/.claude-code/mcp_servers.json
   ```

2. 验证二进制文件路径
   ```bash
   ls -l /path/to/claudemem-mcp
   ```

3. 测试MCP服务器
   ```bash
   claudemem-mcp --store test.cmem
   # 应该看到: "MCP server listening on stdin/stdout"
   ```

4. 查看Claude Code日志
   ```bash
   # macOS
   tail -f ~/Library/Logs/Claude\ Code/app.log

   # Linux
   tail -f ~/.config/Claude\ Code/logs/app.log
   ```

#### Q2: 存储文件损坏

**症状**: "无法读取存储头"错误

**解决方案**:
1. 使用WAL恢复
   ```bash
   claudemem-cli recover store.cmem
   ```

2. 从备份恢复
   ```bash
   cp store.cmem.bak store.cmem
   ```

3. 重新创建存储(最后手段)
   ```bash
   claudemem-cli create store.cmem --force
   ```

#### Q3: 搜索返回空结果

**症状**: search工具总是返回空结果

**解决方案**:
1. 检查存储是否有数据
   ```bash
   claudemem-cli info store.cmem
   ```

2. 重建索引
   ```bash
   claudemem-cli rebuild-index store.cmem --all
   ```

3. 验证搜索查询
   ```bash
   claudemem-cli search store.cmem "test query"
   ```

#### Q4: 性能问题

**症状**: 搜索或查询很慢

**解决方案**:
1. 增加缓存大小
2. 重建索引
3. 检查磁盘IO性能
4. 升级到SSD存储

### 获取帮助

**社区支持**:
- GitHub Issues: https://github.com/your-org/claudemem-rust/issues
- Discord: https://discord.gg/claudemem

**日志收集**:
```bash
# 收集诊断信息
claudemem-cli diagnose --output diagnostics.zip

# 包含:
# - 系统信息
# - 配置文件
# - 最近日志
# - 存储统计
```

---

## 附录

### A. 配置模板

**最小化配置**:
```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/usr/local/bin/claudemem-mcp",
      "args": ["--store", "~/.claude-mem/store.cmem"]
    }
  }
}
```

**生产环境配置**:
```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/usr/local/bin/claudemem-mcp",
      "args": [
        "--store", "/var/lib/claudemem/store.cmem",
        "--log-level", "warn",
        "--cache-size", "256MB",
        "--max-connections", "10"
      ],
      "env": {
        "CLAUDEMEM_LOG": "warn",
        "CLAUDEMEM_BACKUP_DIR": "/backup/claudemem"
      }
    }
  }
}
```

### B. 环境变量

| 变量 | 说明 | 默认值 |
|------|------|--------|
| `CLAUDEMEM_LOG` | 日志级别 | info |
| `CLAUDEMEM_STORE_MAX_SIZE` | 存储大小限制 | 1GB |
| `CLAUDEMEM_CACHE_SIZE` | 缓存大小 | 100MB |
| `CLAUDEMEM_INDEX_RAM_BUDGET` | 索引内存预算 | 256MB |
| `CLAUDEMEM_BACKUP_DIR` | 备份目录 | ~/.claude-mem/backups |

### C. 性能基准

**基于测试环境的性能数据**:

| 操作 | 性能 | 说明 |
|------|------|------|
| 启动时间 | ~5ms | 10x快于TypeScript版本 |
| 搜索延迟 | ~50ms | 4x快于TypeScript版本 |
| 内存占用 | ~3MB | 8x少于TypeScript版本 |
| 写入速度 | ~115 elem/s | 1.15x快于TypeScript版本 |

### D. 相关文档

- [MCP协议规范](https://modelcontextprotocol.io)
- [Claude Code文档](https://docs.anthropic.com/claude-code)
- [claudemem-rust架构文档](./developer/architecture.md)
- [存储格式说明](./storage-format.md)

---

**文档版本**: v0.1.0
**最后更新**: 2026-02-07
**维护者**: ClaudeMem Team
