# ClaudeMem Rust - 使用指南

**掌握 CLI 和守护进程的完整使用方法**

---

## 目录

- [快速开始](#快速开始)
- [CLI 命令参考](#cli-命令参考)
- [守护进程管理](#守护进程管理)
- [HTTP API 使用](#http-api-使用)
- [实用场景](#实用场景)
- [最佳实践](#最佳实践)

---

## 快速开始

### 基础工作流程

```bash
# 1. 创建存储文件
claudemem-cli create myproject.cmem

# 2. 添加观察记录
claudemem-cli put myproject.cmem \
  --type decision \
  --content "采用 Rust 实现高性能系统" \
  --tags rust,performance

# 3. 搜索记忆
claudemem-cli search myproject.cmem "Rust"

# 4. 查看统计信息
claudemem-cli stats myproject.cmem
```

### 启动守护进程

```bash
# 启动后台守护进程
claudemem-daemon start

# 检查状态
claudemem-daemon status

# 查看日志
claudemem-daemon logs
```

---

## CLI 命令参考

### 创建存储

```bash
claudemem-cli create <store-path> [OPTIONS]
```

**选项**:
- `--overwrite`: 覆盖已存在的存储
- `--init-with-demo`: 使用演示数据初始化

**示例**:

```bash
# 基本用法
claudemem-cli create ~/.claudemem/store.cmem

# 覆盖已存在的存储
claudemem-cli create test.cmem --overwrite

# 创建带演示数据的存储
claudemem-cli create demo.cmem --init-with-demo
```

### 添加观察记录

```bash
claudemem-cli put <store-path> [OPTIONS]
```

**选项**:
- `--type <TYPE>`: 观察类型 (`user_message|assistant_message|tool_use|decision|pattern|fix|context`)
- `--content <TEXT>`: 观察内容
- `--tags <TAGS>`: 逗号分隔的标签
- `--metadata <JSON>`: 元数据 (JSON 格式)

**示例**:

```bash
# 添加决策记录
claudemem-cli put store.cmem \
  --type decision \
  --content "使用 PostgreSQL 作为主数据库" \
  --tags database,architecture

# 添加代码模式
claudemem-cli put store.cmem \
  --type pattern \
  --content "使用 Result<T, E> 进行错误处理" \
  --tags rust,best-practices \
  --metadata '{"category": "error-handling", "confidence": 0.95}'

# 添加问题修复
claudemem-cli put store.cmem \
  --type fix \
  --content "修复内存泄漏：连接池未正确释放" \
  --tags bug,performance
```

### 搜索记忆

```bash
claudemem-cli search <store-path> <query> [OPTIONS]
```

**选项**:
- `--limit <N>`: 返回结果数量 (默认: 10)
- `--type <TYPE>`: 过滤观察类型
- `--tags <TAGS>`: 过滤标签
- `--start-time <ISO8601>`: 时间范围开始
- `--end-time <ISO8601>`: 时间范围结束
- `--format <FORMAT>`: 输出格式 (`text|json|markdown`)

**示例**:

```bash
# 基础搜索
claudemem-cli search store.cmem "数据库设计"

# 限制结果数量
claudemem-cli search store.cmem "API" --limit 5

# 按类型过滤
claudemem-cli search store.cmem "错误" --type decision

# 按标签过滤
claudemem-cli search store.cmem "性能" --tags performance,optimization

# 时间范围搜索
claudemem-cli search store.cmem "重构" \
  --start-time "2026-02-01T00:00:00Z" \
  --end-time "2026-02-07T23:59:59Z"

# JSON 格式输出
claudemem-cli search store.cmem "Rust" --format json | jq
```

### 查看时间线

```bash
claudemem-cli timeline <store-path> [OPTIONS]
```

**选项**:
- `--limit <N>`: 返回数量 (默认: 50)
- `--session-id <ID>`: 特定会话
- `--start-time <ISO8601>`: 开始时间
- `--end-time <ISO8601>`: 结束时间

**示例**:

```bash
# 查看最近 50 条记录
claudemem-cli timeline store.cmem

# 查看特定会话
claudemem-cli timeline store.cmem --session-id sess-api-design

# 查看今天的记录
claudemem-cli timeline store.cmem \
  --start-time "2026-02-07T00:00:00Z" \
  --end-time "2026-02-07T23:59:59Z"

# 查看最近 100 条
claudemem-cli timeline store.cmem --limit 100
```

### 生成摘要

```bash
claudemem-cli summarize <store-path> <session-id> [OPTIONS]
```

**选项**:
- `--focus <AREAS>`: 关注点 (`decisions,changes,issues,all`)
- `--detail-level <LEVEL>`: 详细程度 (`brief|standard|detailed`)
- `--output <FILE>`: 输出到文件

**示例**:

```bash
# 生成会话摘要
claudemem-cli summarize store.cmem sess-api-design

# 关注决策和变更
claudemem-cli summarize store.cmem sess-api-design \
  --focus decisions,changes

# 简洁摘要
claudemem-cli summarize store.cmem sess-api-design \
  --detail-level brief

# 保存到文件
claudemem-cli summarize store.cmem sess-api-design \
  --output summary.md
```

### 导入/导出

```bash
# 导入 TypeScript 版本数据
claudemem-cli import <store-path> --from-sqlite <sqlite-db-path>

# 导出到 JSON
claudemem-cli export <store-path> --to-json <output-file>

# 导出特定会话
claudemem-cli export <store-path> --to-json session.json \
  --session-id sess-api-design
```

### 存储维护

```bash
# 查看统计信息
claudemem-cli stats <store-path>

# 重建索引
claudemem-cli rebuild-index <store-path> [--all]

# 压缩存储
claudemem-cli compact <store-path>

# 验证完整性
claudemem-cli verify <store-path>

# 修复损坏的存储
claudemem-cli repair <store-path>
```

**示例**:

```bash
# 查看存储统计
claudemem-cli stats store.cmem
# 输出:
# Observations: 1,234
# Sessions: 45
# Summaries: 38
# Store size: 31.4 MB
# Index size: 3.2 MB

# 重建所有索引
claudemem-cli rebuild-index store.cmem --all

# 压缩存储 (释放空间)
claudemem-cli compact store.cmem

# 验证存储完整性
claudemem-cli verify store.cmem
```

---

## 守护进程管理

### 启动守护进程

```bash
# 基础启动
claudemem-daemon start

# 指定端口
claudemem-daemon start --port 8080

# 指定存储路径
claudemem-daemon start --store-path /custom/path/store.cmem

# 前台运行 (调试模式)
claudemem-daemon start --foreground

# 启用调试日志
claudemem-daemon start --debug
```

### 守护进程状态

```bash
# 查看状态
claudemem-daemon status

# 输出示例:
# ● claudemem-daemon is running (PID: 12345)
#   URL: http://localhost:37777
#   Store: ~/.claudemem/store.cmem
#   Uptime: 2 hours, 15 minutes
```

### 停止守护进程

```bash
# 优雅停止
claudemem-daemon stop

# 强制停止
claudemem-daemon stop --force

# 重启
claudemem-daemon restart
```

### 日志管理

```bash
# 查看最近日志
claudemem-daemon logs

# 实时跟踪日志
claudemem-daemon logs --follow

# 查看最近 100 行
claudemem-daemon logs --tail 100

# 过滤错误日志
claudemem-daemon logs --level error
```

### 配置文件

守护进程配置文件位置: `~/.claudemem/daemon.toml`

```toml
[daemon]
# HTTP 服务端口
port = 37777

# 绑定地址
host = "127.0.0.1"

# 存储路径
store_path = "~/.claudemem/store.cmem"

[logging]
# 日志级别: error, warn, info, debug, trace
level = "info"

# 日志格式: json, pretty
format = "pretty"

# 日志轮转: daily, hourly, never
rotation = "daily"

# 日志目录
directory = "~/.claudemem/logs"

[store]
# 缓存大小 (MB)
cache_size_mb = 256

# 启用压缩
compression = true

# WAL 大小 (MB)
wal_size_mb = 64

[api]
# 启用 CORS
cors_enabled = true

# 最大请求大小 (MB)
max_request_size_mb = 10
```

---

## HTTP API 使用

### 启动 API 服务器

```bash
# 方式 1: 使用守护进程 (推荐)
claudemem-daemon start
# API 默认在 http://localhost:37777

# 方式 2: 直接使用 CLI
claudemem-cli serve store.cmem --port 37777
```

### 健康检查

```bash
curl http://localhost:37777/health

# 响应:
# {"status":"ok","version":"0.1.0","uptime":3600}
```

### 添加观察记录

```bash
curl -X POST http://localhost:37777/api/observations \
  -H "Content-Type: application/json" \
  -d '{
    "type": "decision",
    "content": "采用 Rust 实现",
    "tags": ["rust", "architecture"],
    "metadata": {
      "confidence": 0.9
    }
  }'

# 响应:
# {"id":"obs-1234567890-abcd","status":"created"}
```

### 搜索

```bash
# 基础搜索
curl "http://localhost:37777/api/search?q=Rust&limit=10"

# 高级搜索
curl -G http://localhost:37777/api/search \
  -d "q=性能优化" \
  -d "limit=20" \
  -d "type=decision" \
  -d "start_time=2026-02-01T00:00:00Z"

# 响应:
# {
#   "total": 5,
#   "results": [
#     {
#       "id": "obs-001",
#       "score": 0.92,
#       "observation": {...}
#     },
#     ...
#   ]
# }
```

### 获取时间线

```bash
curl "http://localhost:37777/api/timeline?session_id=sess-api-design&limit=50"

# 响应:
# {
#   "session_id": "sess-api-design",
#   "observations": [
#     {"id": "obs-001", "timestamp": "...", "content": "..."},
#     ...
#   ]
# }
```

### 获取会话列表

```bash
curl http://localhost:37777/api/sessions

# 响应:
# {
#   "sessions": [
#     {
#       "id": "sess-001",
#       "project": "myproject",
#       "started_at": "2026-02-07T09:00:00Z",
#       "observation_count": 12
#     },
#     ...
#   ]
# }
```

### 生成摘要

```bash
curl -X POST http://localhost:37777/api/summaries \
  -H "Content-Type: application/json" \
  -d '{
    "session_id": "sess-api-design",
    "focus": ["decisions", "changes"],
    "detail_level": "standard"
  }'

# 响应:
# {
#   "id": "sum-001",
#   "content": "## 关键决策\n\n1. 采用 RESTful 架构...",
#   "key_points": [...]
# }
```

---

## 实用场景

### 场景 1: 项目知识库管理

```bash
# 1. 为项目创建专用存储
claudemem-cli create project-alpha.cmem

# 2. 记录架构决策
claudemem-cli put project-alpha.cmem \
  --type decision \
  --content "使用微服务架构，每个服务独立部署" \
  --tags architecture,microservices

# 3. 记录代码模式
claudemem-cli put project-alpha.cmem \
  --type pattern \
  --content "使用 Repository 模式封装数据访问逻辑" \
  --tags design-pattern,data-access

# 4. 记录问题解决方案
claudemem-cli put project-alpha.cmem \
  --type fix \
  --content "解决 N+1 查询问题：使用 DataLoader 批量加载" \
  --tags performance,optimization

# 5. 搜索特定主题
claudemem-cli search project-alpha.cmem "性能"
```

### 场景 2: 学习笔记管理

```bash
# 创建学习笔记存储
claudemem-cli create rust-learning.cmem

# 记录重要概念
claudemem-cli put rust-learning.cmem \
  --type context \
  --content "Rust 的所有权系统确保内存安全，无需垃圾回收" \
  --tags rust,ownership,memory-safety

# 记录最佳实践
claudemem-cli put rust-learning.cmem \
  --type pattern \
  --content "使用 Arc 共享不可变数据，使用 Mutex 共享可变数据" \
  --tags rust,concurrency,best-practices

# 按主题复习
claudemem-cli search rust-learning.cmem "并发" --limit 20
```

### 场景 3: 代码审查记录

```bash
# 审查记录存储
claudemem-cli create code-reviews.cmem

# 记录审查发现
claudemem-cli put code-reviews.cmem \
  --type fix \
  --content "PR #123: 建议使用 enum 而不是布尔参数" \
  --tags code-review,api-design \
  --metadata '{"pr": 123, "severity": "suggestion"}'

# 查找特定 PR 的审查记录
claudemem-cli search code-reviews.cmem "PR #123"
```

### 场景 4: 会议记录

```bash
# 会议记录存储
claudemem-cli create meetings.cmem

# 记录会议要点
claudemem-cli put meetings.cmem \
  --type context \
  --content "2026-02-07 技术评审：决定迁移到 Rust" \
  --tags meeting,tech-review

# 记录行动项
claudemem-cli put meetings.cmem \
  --type fix \
  --content "行动项：完成 POC 验证 Rust 性能优势" \
  --tags meeting,action-item

# 查看所有会议决策
claudemem-cli search meetings.cmem "决策" --type decision
```

### 场景 5: 故障排查知识库

```bash
# 故障排查存储
claudemem-cli create troubleshooting.cmem

# 记录问题和解决方案
claudemem-cli put troubleshooting.cmem \
  --type fix \
  --content "问题：API 响应慢。解决方案：添加数据库索引，查询时间从 500ms 降至 50ms" \
  --tags performance,database,optimization

# 搜索类似问题
claudemem-cli search troubleshooting.cmem "API 响应慢"
```

---

## 最佳实践

### 1. 存储组织

**推荐策略**: 按项目/用途分离存储

```bash
# 项目专用存储
~/projects/myproject/.claudemem/store.cmem

# 学习笔记
~/knowledge/learning/rust.cmem

# 工作记录
~/work/reviews.cmem

# 个人知识库
~/knowledge/personal/ideas.cmem
```

### 2. 标签系统

**推荐标签分类**:

```bash
# 技术栈
rust, python, typescript, postgresql, redis

# 领域
architecture, performance, security, testing, deployment

# 类型
design-pattern, best-practice, anti-pattern, idiom

# 优先级
critical, important, nice-to-have

# 状态
draft, reviewed, approved, implemented
```

### 3. 定期维护

```bash
# 每周备份
crontab -e
0 2 * * 0 cp -r ~/.claudemem ~/backups/claudemem-$(date +\%Y\%m\%d)

# 每月压缩
0 3 1 * * claudemem-cli compact ~/.claudemem/store.cmem

# 每月重建索引
0 4 1 * * claudemem-cli rebuild-index ~/.claudemem/store.cmem --all
```

### 4. 性能优化

```toml
# ~/.claudemem/daemon.toml
[store]
# 增加缓存 (如果有足够内存)
cache_size_mb = 512

# 启用压缩
compression = true
compression_level = 3

# 调整 WAL 大小
wal_size_mb = 64
```

### 5. 安全建议

```bash
# 设置正确的文件权限
chmod 600 ~/.claudemem/store.cmem
chmod 700 ~/.claudemem/

# 敏感信息不要存储在记忆中
# 使用环境变量或密钥管理系统
```

---

## 高级技巧

### 批量导入

```bash
# 从 JSON 文件导入
cat observations.json | jq -c '.[]' | while read line; do
  claudemem-cli put store.cmem --json "$line"
done
```

### 定时摘要

```bash
# 每天自动生成前一天的摘要
claudemem-cli summarize store.cmem sess-$(date -d yesterday +%Y%m%d) \
  --output daily-summaries/$(date -d yesterday +%Y%m%d).md
```

### 跨存储搜索

```bash
# 搜索多个存储文件
for store in ~/.claudemem/*.cmem; do
  echo "=== Searching $store ==="
  claudemem-cli search "$store" "Rust"
done
```

---

## 下一步

- **[Claude Code 集成](04-claude-code-integration.md)** - 了解如何与 Claude Code 集成
- **[API 参考](06-api-reference.md)** - 完整的 HTTP API 文档
- **[故障排查](07-troubleshooting.md)** - 解决常见问题

---

**最后更新**: 2026年2月10日
**版本**: v0.1.0-beta
