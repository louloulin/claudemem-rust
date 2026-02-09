# CLI命令参考

ClaudeMem提供功能完整的命令行界面（CLI），用于管理存储、查询数据、启动守护进程以及导入导出数据。

## 📋 目录

- [安装CLI](#安装cli)
- [命令概览](#命令概览)
- [核心命令](#核心命令)
  - [init - 初始化存储](#init---初始化存储)
  - [serve - 启动HTTP服务器](#serve---启动http服务器)
  - [query - 查询记忆](#query---查询记忆)
  - [import - 导入数据](#import---导入数据)
  - [export - 导出数据](#export---导出数据)
- [守护进程命令](#守护进程命令)
  - [daemon-start - 启动守护进程](#daemon-start---启动守护进程)
  - [daemon-stop - 停止守护进程](#daemon-stop---停止守护进程)
  - [daemon-status - 检查状态](#daemon-status---检查状态)
- [全局选项](#全局选项)
- [环境变量](#环境变量)
- [使用示例](#使用示例)
- [故障排查](#故障排查)

## 安装CLI

CLI工具是ClaudeMem的核心组件之一。安装方法请参阅[安装指南](./01-installation.md)。

验证安装：

```bash
claudemem --version
claudemem --help
```

## 命令概览

ClaudeMem CLI提供以下命令：

| 命令 | 描述 | 用途 |
|------|------|------|
| `init` | 初始化存储 | 创建新的存储目录 |
| `serve` | 启动HTTP服务器 | 提供REST API服务 |
| `query` | 查询记忆 | 全文搜索已存储的记忆 |
| `import` | 导入数据 | 从TypeScript版本导入 |
| `export` | 导出数据 | 导出为JSON格式 |
| `daemon-start` | 启动守护进程 | 后台运行服务 |
| `daemon-stop` | 停止守护进程 | 终止后台服务 |
| `daemon-status` | 检查守护进程状态 | 查看运行状态 |

## 核心命令

### init - 初始化存储

创建新的ClaudeMem存储目录。

**语法**：
```bash
claudemem init [-p <path>]
```

**参数**：
- `-p, --path <path>`: 存储目录路径（可选，默认：`./claudemem-data`）

**示例**：

使用默认路径：
```bash
claudemem init
# 输出：Store initialized at ./claudemem-data
```

指定自定义路径：
```bash
claudemem init --path ~/.claude-mem/store
# 输出：Store initialized at ~/.claude-mem/store
```

**注意事项**：
- 目录必须不存在
- 程序会自动创建目录结构
- 初始化后可使用其他命令操作该存储

---

### serve - 启动HTTP服务器

启动ClaudeMem HTTP API服务器，提供RESTful接口。

**语法**：
```bash
claudemem serve [-p <port>] [-h <host>] [-s <store>]
```

**参数**：
- `-p, --port <port>`: 监听端口号（默认：`37777`）
- `-h, --host <host>`: 绑定主机地址（默认：`127.0.0.1`）
- `-s, --store <store>`: `.cmem`存储文件路径（默认：`./claudemem.cmem`）

**示例**：

默认配置启动：
```bash
claudemem serve
# 输出：
# ClaudeMem API server starting on http://127.0.0.1:37777
# Store: ./claudemem.cmem
#
# Press Ctrl+C to stop the server
```

自定义端口和主机：
```bash
claudemem serve --port 8080 --host 0.0.0.0 --store /data/memories.cmem
```

使用环境变量：
```bash
export CLAUDEMEM_PORT=8080
export CLAUDEMEM_HOST=0.0.0.0
export CLAUDEMEM_STORE=/data/memories.cmem
claudemem serve
```

**API端点**（启动后访问）：
- `GET /` - 服务器状态
- `POST /memories` - 存储记忆
- `GET /memories/:id` - 获取记忆
- `GET /search?q=<query>` - 搜索记忆

**注意事项**：
- 端口37777用于向后兼容TypeScript版本
- 服务器默认只监听本地（127.0.0.1），需显式指定`0.0.0.0`才能外部访问
- 使用`Ctrl+C`停止服务器

---

### query - 查询记忆

在存储中执行全文搜索，查找相关的记忆。

**语法**：
```bash
claudemem query <query> [-l <limit>] [-s <store>]
```

**参数**：
- `<query>`: 搜索查询词（必需）
- `-l, --limit <limit>`: 最大结果数量（默认：`10`）
- `-s, --store <store>`: `.cmem`存储文件路径（默认：`./claudemem.cmem`）

**示例**：

基本搜索：
```bash
claudemem query "Rust内存管理"
# 输出：
# 🔍 ClaudeMem Query
# 📝 Query: Rust内存管理
# 💾 Store: ./claudemem.cmem
#
# ✅ Found 2 result(s):
#
# 1. mem-20250209-abc123
#    Type: Technical
#    Created: 2025-02-09 10:30:00 UTC
#    Tags: rust, memory, ownership
#    Content: Rust的内存管理通过所有权、借用和生命周期系统实现编译时安全...
#
# 2. mem-20250209-def456
#    Type: Decision
#    Created: 2025-02-09 11:15:00 UTC
#    Tags: rust, decision, arc
#    Content: 决定在多线程场景中使用Arc<T>而非Rc<T>...
```

限制结果数量：
```bash
claudemem query "API设计" --limit 5
```

指定存储文件：
```bash
claudemem query "性能优化" --store ~/.claude-mem/store.cmem
```

**搜索功能**：
- 全文搜索，支持中文
- 按相关性排序
- 显示记忆类型、创建时间、标签
- 内容预览（前100字符）

**注意事项**：
- 搜索词至少2个字符
- 空结果表示未找到匹配
- 存储文件不存在会报错

---

### import - 导入数据

从TypeScript版ClaudeMem的SQLite数据库导入数据到Rust版本。

**语法**：
```bash
claudemem import -p <sqlite_path> [-s <store>]
```

**参数**：
- `-p, --path <sqlite_path>`: SQLite数据库文件路径（必需）
- `-s, --store <store>`: 目标`.cmem`存储文件路径（默认：`./claudemem.cmem`）

**示例**：

基本导入：
```bash
claudemem import --path ~/.claude-mem/database.db
# 输出：
# 🔄 ClaudeMem Data Import
# 📂 Source: ~/.claude-mem/database.db
# 💾 Target: ./claudemem.cmem
#
# <进度条显示导入进度>
#
# ✅ Import successful!
#    Sessions: 45
#    Observations: 1230
#    Summaries: 38
# 💾 Data saved to: ./claudemem.cmem
```

导入到指定存储：
```bash
claudemem import --path ~/ts-claude-mem/database.db --store ~/rust-claude-mem/migrated.cmem
```

**导入内容**：
- **Sessions**: 会话元数据（项目、用户提示、时间戳）
- **Observations**: 观察记录（工具使用、消息、系统事件）
- **Summaries**: 会话摘要和关键点

**导入过程**：
1. 创建SQLite数据库备份（`.db.backup`）
2. 导入sessions表
3. 导入observations表
4. 导入summaries表
5. 刷新WAL确保持久化

**数据映射**：
| TypeScript | Rust |
|------------|------|
| `tool_use` | `ToolUse` |
| `user_message` | `UserMessage` |
| `assistant_message` | `AssistantMessage` |
| `system_event` | `SystemEvent` |

**注意事项**：
- SQLite数据库必须存在
- 自动创建备份以防数据丢失
- 目标存储不存在会自动创建
- 导入过程中显示进度条
- 任何错误都会在最后显示错误计数

---

### export - 导出数据

将ClaudeMem存储导出为JSON格式，用于备份或迁移。

**语法**：
```bash
claudemem export -o <output> [-s <store>]
```

**参数**：
- `-o, --output <output>`: 输出JSON文件路径（必需）
- `-s, --store <store>`: `.cmem`存储文件路径（默认：`./claudemem.cmem`）

**示例**：

基本导出：
```bash
claudemem export --output backup-20250209.json
# 输出：
# 📤 ClaudeMem Data Export
# 💾 Source: ./claudemem.cmem
# 📄 Target: backup-20250209.json
#
# ✅ Export successful!
# 📄 Data exported to: backup-20250209.json
```

导出到指定目录：
```bash
claudemem export --output ~/backups/claudemem-$(date +%Y%m%d).json
```

**输出格式**：
```json
{
  "version": "1.0",
  "exported_at": "2025-02-09T12:00:00Z",
  "sessions": [
    {
      "id": "session-123",
      "project": "my-project",
      "user_prompt": "Initial prompt",
      "started_at": "2025-02-09T10:00:00Z"
    }
  ],
  "observations": [],
  "summaries": []
}
```

**注意事项**：
- 自动创建输出目录（如需要）
- 当前版本为简化导出，仅提供基本结构
- 未来版本将包含完整数据导出

---

## 守护进程命令

ClaudeMem提供守护进程（daemon）功能，允许在后台运行服务。

### daemon-start - 启动守护进程

在后台启动ClaudeMem守护进程。

**语法**：
```bash
claudemem daemon-start [-s <store>] [-p <pidfile>] [-l <log_dir>]
```

**参数**：
- `-s, --store <store>`: `.cmem`存储文件路径（默认：`./claudemem.cmem`）
- `-p, --pidfile <pidfile>`: PID文件路径（默认：`/tmp/claudemem-daemon.pid`）
- `-l, --log-dir <log_dir>`: 日志目录（默认：`/tmp/claudemem-logs`）

**示例**：

基本启动：
```bash
claudemem daemon-start
# 输出：
# 🚀 Starting ClaudeMem Daemon
# 💾 Store: ./claudemem.cmem
# 📋 PID file: /tmp/claudemem-daemon.pid
# 📁 Log directory: /tmp/claudemem-logs
# ✅ Daemon initialized successfully
# 📋 PID file: /tmp/claudemem-daemon.pid
#
# Daemon is running. Press Ctrl+C to stop.
#
# To stop from another terminal, run:
#   claudemem daemon-stop --pidfile /tmp/claudemem-daemon.pid
```

自定义配置：
```bash
claudemem daemon-start \
  --store ~/.claude-mem/store.cmem \
  --pidfile ~/.claude-mem/daemon.pid \
  --log-dir ~/.claude-mem/logs
```

**守护进程特性**：
- 后台运行，不占用终端
- 自动创建日志目录
- PID文件管理进程
- 支持优雅关闭

**注意事项**：
- 默认配置下，日志存储在`/tmp`，系统重启后可能丢失
- 生产环境建议使用自定义路径
- 使用`Ctrl+C`停止前台运行的守护进程

---

### daemon-stop - 停止守护进程

优雅地停止正在运行的ClaudeMem守护进程。

**语法**：
```bash
claudemem daemon-stop [-p <pidfile>]
```

**参数**：
- `-p, --pidfile <pidfile>`: PID文件路径（默认：`/tmp/claudemem-daemon.pid`）

**示例**：

基本停止：
```bash
claudemem daemon-stop
# 输出：
# 🛑 Stopping ClaudeMem Daemon
# 📋 PID file: /tmp/claudemem-daemon.pid
# 📋 Process ID: 12345
# ⏳ Sending termination signal...
# ✅ SIGTERM sent to process 12345
# ✅ Daemon stopped gracefully
# 🗑️  PID file removed
```

使用自定义PID文件：
```bash
claudemem daemon-stop --pidfile ~/.claude-mem/daemon.pid
```

**关闭流程**：
1. 读取PID文件获取进程ID
2. 发送`SIGTERM`信号（Unix）或`taskkill`（Windows）
3. 等待最多5秒，允许优雅关闭
4. 如超时，强制终止（`SIGKILL`）
5. 删除PID文件

**注意事项**：
- PID文件不存在时不会报错
- 进程未运行时清理过期的PID文件
- 强制终止可能导致未保存数据丢失

---

### daemon-status - 检查状态

检查ClaudeMem守护进程的运行状态。

**语法**：
```bash
claudemem daemon-status [-p <pidfile>]
```

**参数**：
- `-p, --pidfile <pidfile>`: PID文件路径（默认：`/tmp/claudemem-daemon.pid`）

**示例**：

守护进程运行中：
```bash
claudemem daemon-status
# 输出：
# 📊 ClaudeMem Daemon Status
# 📋 PID file: /tmp/claudemem-daemon.pid
# 📋 Process ID: 12345
# ✅ Daemon is running
# 💚 Health: Unknown (health check endpoint not implemented)
```

守护进程未运行：
```bash
claudemem daemon-status
# 输出：
# 📊 ClaudeMem Daemon Status
# 📋 PID file: /tmp/claudemem-daemon.pid
# ❌ Daemon is not running (stale PID file)
# 💡 Remove the PID file with: rm /tmp/claudemem-daemon.pid
```

无PID文件：
```bash
claudemem daemon-status
# 输出：
# 📊 ClaudeMem Daemon Status
# 📋 PID file: /tmp/claudemem-daemon.pid
# ❌ Daemon is not running (no PID file)
```

**状态信息**：
- 进程ID
- 运行状态
- 健康状态（未来版本）

---

## 全局选项

所有命令都支持以下全局选项：

```bash
claudemem [GLOBAL_OPTIONS] <COMMAND> [COMMAND_OPTIONS]
```

| 选项 | 描述 |
|------|------|
| `-h, --help` | 显示帮助信息 |
| `-V, --version` | 显示版本号 |

**示例**：

查看帮助：
```bash
claudemem --help           # 总体帮助
claudemem query --help     # query命令帮助
claudemem import --help    # import命令帮助
```

查看版本：
```bash
claudemem --version
# 输出：claudemem 0.1.0
```

---

## 环境变量

ClaudeMem CLI支持通过环境变量配置默认值。

| 变量 | 描述 | 默认值 |
|------|------|--------|
| `CLAUDEMEM_STORE` | 默认存储文件路径 | `./claudemem.cmem` |
| `CLAUDEMEM_HOST` | 默认服务器主机 | `127.0.0.1` |
| `CLAUDEMEM_PORT` | 默认服务器端口 | `37777` |
| `CLAUDEMEM_PIDFILE` | 默认PID文件路径 | `/tmp/claudemem-daemon.pid` |
| `CLAUDEMEM_LOG_DIR` | 默认日志目录 | `/tmp/claudemem-logs` |

**示例**：

设置环境变量：
```bash
export CLAUDEMEM_STORE=~/.claude-mem/store.cmem
export CLAUDEMEM_PORT=8080

# 现在可以省略参数
claudemem serve                    # 使用端口8080
claudemem query "测试"             # 使用~/.claude-mem/store.cmem
```

永久配置（添加到`~/.bashrc`或`~/.zshrc`）：
```bash
echo 'export CLAUDEMEM_STORE=~/.claude-mem/store.cmem' >> ~/.bashrc
echo 'export CLAUDEMEM_PORT=8080' >> ~/.bashrc
source ~/.bashrc
```

**注意事项**：
- 命令行参数优先级高于环境变量
- 服务器命令（`serve`）会读取环境变量
- 守护进程命令不支持环境变量配置存储路径

---

## 使用示例

### 场景1：快速查询

已存在存储文件，快速搜索：

```bash
# 1. 查询最近的API设计讨论
claudemem query "API设计"

# 2. 限制结果数量
claudemem query "性能优化" --limit 3

# 3. 使用不同的存储
claudemem query "Bug修复" --store ~/project-memories.cmem
```

### 场景2：从TypeScript版本迁移

完整迁移流程：

```bash
# 1. 确认TypeScript版本数据库位置
ls ~/.claude-mem/database.db

# 2. 执行导入（自动备份）
claudemem import --path ~/.claude-mem/database.db --store migrated.cmem

# 3. 验证导入结果
claudemem query "test" --store migrated.cmem --limit 5

# 4. 启动服务器使用新存储
claudemem serve --store migrated.cmem --port 8080
```

### 场景3：后台运行守护进程

生产环境部署：

```bash
# 1. 启动守护进程
claudemem daemon-start \
  --store /data/claudemem/store.cmem \
  --pidfile /var/run/claudemem.pid \
  --log-dir /var/log/claudemem

# 2. 检查状态
claudemem daemon-status --pidfile /var/run/claudemem.pid

# 3. 后续操作（守护进程在后台运行）
claudemem query "监控" --store /data/claudemem/store.cmem

# 4. 停止守护进程
claudemem daemon-stop --pidfile /var/run/claudemem.pid
```

### 场景4：开发环境快速启动

本地开发使用默认配置：

```bash
# 1. 初始化存储（首次）
claudemem init --path ./dev-store

# 2. 启动服务器
claudemem serve --store ./dev-store/claudemem.cmem --port 37777

# 3. 在另一个终端查询
claudemem query "开发进度" --store ./dev-store/claudemem.cmem
```

---

## 故障排查

### 问题1：找不到存储文件

**错误信息**：
```
❌ Store file not found: ./claudemem.cmem
   Hint: Create a store first or check the path
```

**解决方案**：
1. 检查文件路径是否正确
2. 使用`--store`参数指定正确路径
3. 如果首次使用，执行`claudemem init`初始化

### 问题2：守护进程无法停止

**错误信息**：
```
⚠️  Process is not responding to SIGTERM
⚠️  Force killing process
```

**解决方案**：
1. 守护进程会自动尝试强制终止
2. 手动终止：`kill -9 <PID>`（Unix）或`taskkill /F /PID <PID>`（Windows）
3. 删除PID文件：`rm /tmp/claudemem-daemon.pid`

### 问题3：导入失败

**错误信息**：
```
❌ Import failed: SQLite database not found: /path/to/db
```

**解决方案**：
1. 确认TypeScript版ClaudeMem已安装
2. 检查数据库路径：`~/.claude-mem/database.db`
3. 验证文件权限：`ls -l ~/.claude-mem/database.db`

### 问题4：端口已被占用

**错误信息**：
```
Error: Address already in use (os error 48)
```

**解决方案**：
1. 查找占用进程：`lsof -i :37777`（macOS/Linux）或`netstat -ano | findstr :37777`（Windows）
2. 停止占用进程或使用其他端口：`claudemem serve --port 8080`

### 问题5：搜索无结果

**可能原因**：
- 存储为空（未存储任何记忆）
- 搜索词拼写错误
- 搜索词太短（少于2字符）

**解决方案**：
1. 验证存储内容：导出为JSON检查
2. 使用更通用的搜索词
3. 限制结果数量为0查看所有内容（功能待实现）

---

## 相关文档

- [安装指南](./01-installation.md) - 安装和配置ClaudeMem
- [快速开始](./02-quickstart.md) - 5分钟上手指南
- [架构说明](./03-architecture.md) - 系统架构和组件
- [MCP集成指南](./06-mcp-integration.md) - 与Claude Code集成
- [配置指南](./09-configuration.md) - 高级配置选项
- [故障排查](./10-troubleshooting.md) - 完整故障排查指南
