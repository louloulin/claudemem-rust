# API 参考手册

**ClaudeMem RESTful API 和 MCP 协议完整参考**

## 目录

- [API 概述](#api-概述)
- [RESTful API](#restful-api)
  - [健康检查](#健康检查)
  - [观察记录管理](#观察记录管理)
  - [搜索和检索](#搜索和检索)
  - [会话管理](#会话管理)
  - [摘要管理](#摘要管理)
- [MCP 协议](#mcp-协议)
  - [MCP 工具](#mcp-工具)
  - [MCP 资源](#mcp-资源)
  - [MCP 提示模板](#mcp-提示模板)
- [数据模型](#数据模型)
- [错误处理](#错误处理)

---

## API 概述

ClaudeMem 提供两种 API 接口：

### 1. RESTful HTTP API

- **基础 URL**: `http://localhost:37777`
- **协议**: HTTP/1.1
- **数据格式**: JSON
- **认证**: 当前版本无需认证（本地开发）
- **版本**: v0.1.0

### 2. MCP 协议（模型上下文协议）

- **协议版本**: 2025-03-26
- **传输方式**: JSON-RPC 2.0 over stdio
- **用途**: 与 Claude Code 集成
- **详细说明**: 参见 [MCP 集成指南](./06-mcp-integration.md)

---

## RESTful API

### 健康检查

#### GET /health

检查 API 服务器运行状态。

**请求示例**:
```bash
curl http://localhost:37777/health
```

**响应示例**:
```json
{
  "status": "ok",
  "version": "0.1.0"
}
```

**状态码**:
- `200 OK` - 服务器正常运行

---

#### GET /metrics

获取 API 指标和统计信息。

**请求示例**:
```bash
curl http://localhost:37777/metrics
```

**响应示例**:
```json
{
  "uptime_seconds": 3600,
  "total_memories": 150,
  "total_sessions": 12,
  "total_observations": 450
}
```

**字段说明**:
| 字段 | 类型 | 说明 |
|------|------|------|
| `uptime_seconds` | integer | 服务器运行时长（秒） |
| `total_memories` | integer | 存储的记忆总数 |
| `total_sessions` | integer | 会话总数 |
| `total_observations` | integer | 观察记录总数 |

---

#### GET /api/health

检查 API 端点运行状态（与 `/health` 相同）。

**响应**: 同 `GET /health`

---

### 观察记录管理

#### POST /api/observations

创建新的观察记录。

**请求体**:
```json
{
  "session_id": "session-123",
  "timestamp": "2026-02-09T12:00:00Z",
  "observation_type": "user_message",
  "content": "用户的消息内容",
  "metadata": {
    "project": "my-project",
    "tags": ["bugfix", "api"]
  },
  "embedding": [0.1, 0.2, 0.3, ...]
}
```

**字段说明**:

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID（1-100 字符） |
| `timestamp` | string | ✅ | ISO 8601 格式时间戳 |
| `observation_type` | string | ✅ | 观察类型（见下表） |
| `content` | string | ✅ | 观察内容（1-100000 字符） |
| `metadata` | object | ❌ | 元数据键值对 |
| `embedding` | array | ❌ | 向量嵌入（1-3072 维） |

**观察类型** (`observation_type`):
- `user_message` - 用户消息
- `assistant_message` - 助手消息
- `tool_use` - 工具使用
- `tool_result` - 工具结果
- `system` - 系统事件
- `other` - 其他类型

**响应示例**:
```json
{
  "id": "obs-456"
}
```

**状态码**:
- `200 OK` - 创建成功
- `400 Bad Request` - 请求参数无效

---

#### GET /api/observations

获取观察记录列表（支持分页）。

**查询参数**:

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `offset` | integer | ❌ | 0 | 跳过的记录数 |
| `limit` | integer | ❌ | 20 | 返回的记录数 |

**请求示例**:
```bash
curl "http://localhost:37777/api/observations?offset=0&limit=10"
```

**响应示例**:
```json
{
  "observations": [
    {
      "id": "obs-1",
      "session_id": "session-123",
      "timestamp": "2026-02-09T12:00:00Z",
      "observation_type": "user_message",
      "content": "用户的消息内容",
      "metadata": {
        "project": "my-project"
      }
    }
  ],
  "offset": 0,
  "limit": 10,
  "total": 150
}
```

---

#### GET /api/observations/{id}

获取指定 ID 的观察记录详情。

**路径参数**:
- `id` - 观察 ID（字符串）

**请求示例**:
```bash
curl http://localhost:37777/api/observations/obs-456
```

**响应示例**:
```json
{
  "id": "obs-456",
  "session_id": "session-123",
  "timestamp": "2026-02-09T12:00:00Z",
  "observation_type": "user_message",
  "content": "用户的消息内容",
  "metadata": {
    "project": "my-project",
    "tags": ["bugfix", "api"]
  }
}
```

**状态码**:
- `200 OK` - 成功获取
- `404 Not Found` - 记录不存在

---

#### DELETE /api/observations/{id}

删除指定的观察记录。

**路径参数**:
- `id` - 观察 ID（字符串）

**请求示例**:
```bash
curl -X DELETE http://localhost:37777/api/observations/obs-456
```

**响应示例**:
```json
{
  "id": "obs-456",
  "deleted": true
}
```

**状态码**:
- `200 OK` - 删除成功
- `404 Not Found` - 记录不存在

---

### 搜索和检索

#### POST /api/search

混合搜索（关键词 + 语义向量 + 时间）。

**请求体**:
```json
{
  "query": "搜索关键词",
  "embedding": [0.1, 0.2, 0.3, ...],
  "limit": 20
}
```

**字段说明**:

| 字段 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `query` | string | ❌ | null | 关键词搜索 |
| `embedding` | array | ❌ | null | 向量嵌入搜索（1-3072 维） |
| `limit` | integer | ❌ | 20 | 最大结果数 |

**搜索策略**:
- 提供关键词 `query` → 关键词搜索（Tantivy 全文检索）
- 提供向量 `embedding` → 语义搜索（HNSW 向量检索）
- 同时提供两者 → **混合搜索**（RRF 排名融合）

**响应示例**:
```json
{
  "results": [
    {
      "id": "obs-123",
      "score": 0.95,
      "content": "匹配的内容预览..."
    },
    {
      "id": "obs-456",
      "score": 0.87,
      "content": "另一个匹配的内容..."
    }
  ],
  "query": "搜索关键词"
}
```

**字段说明**:
- `score` - 相关性分数（0-1，越高越相关）
- `content` - 内容预览（完整内容需通过 `GET /api/observations/{id}` 获取）

---

#### GET /api/timeline/{session_id}

获取指定会话的时间线。

**路径参数**:
- `session_id` - 会话 ID（字符串）

**请求示例**:
```bash
curl http://localhost:37777/api/timeline/session-123
```

**响应示例**:
```json
{
  "session_id": "session-123",
  "entries": [
    {
      "id": "obs-1",
      "timestamp": "2026-02-09T12:00:00Z",
      "content": "用户的消息",
      "observation_type": "user_message"
    },
    {
      "id": "obs-2",
      "timestamp": "2026-02-09T12:01:00Z",
      "content": "助手的回复",
      "observation_type": "assistant_message"
    }
  ]
}
```

**用途**:
- 查看会话的完整上下文
- 理解事件发生顺序
- 调试和问题排查

---

### 会话管理

#### POST /api/sessions

创建新会话。

**请求体**:
```json
{
  "project": "my-project",
  "user_prompt": "用户的目标或问题"
}
```

**字段说明**:

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `project` | string | ✅ | 项目名称 |
| `user_prompt` | string | ✅ | 用户的初始提示 |

**响应示例**:
```json
{
  "id": "session-789"
}
```

---

#### GET /api/sessions

获取会话列表（支持分页）。

**查询参数**:

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `offset` | integer | ❌ | 0 | 跳过的记录数 |
| `limit` | integer | ❌ | 20 | 返回的记录数 |

**请求示例**:
```bash
curl "http://localhost:37777/api/sessions?offset=0&limit=10"
```

**响应示例**:
```json
{
  "sessions": [
    {
      "id": "session-123",
      "project": "my-project",
      "user_prompt": "用户的目标或问题",
      "status": "active",
      "started_at": "2026-02-09T12:00:00Z",
      "observation_count": 25
    }
  ],
  "total": 12
}
```

---

#### GET /api/sessions/{id}

获取指定会话的详情。

**路径参数**:
- `id` - 会话 ID（字符串）

**请求示例**:
```bash
curl http://localhost:37777/api/sessions/session-123
```

**响应示例**:
```json
{
  "id": "session-123",
  "project": "my-project",
  "user_prompt": "用户的目标或问题",
  "status": "active",
  "started_at": "2026-02-09T12:00:00Z",
  "observation_count": 25
}
```

**状态码**:
- `200 OK` - 成功获取
- `404 Not Found` - 会话不存在

---

#### PUT /api/sessions/{id}

更新会话属性。

**路径参数**:
- `id` - 会话 ID（字符串）

**请求体**:
```json
{
  "project": "updated-project",
  "user_prompt": "更新的提示",
  "status": "completed"
}
```

**字段说明**（均为可选）:

| 字段 | 类型 | 说明 |
|------|------|------|
| `project` | string | 项目名称 |
| `user_prompt` | string | 用户提示 |
| `status` | string | 会话状态 |

**响应示例**:
```json
{
  "id": "session-123",
  "updated": true
}
```

---

#### DELETE /api/sessions/{id}

结束会话。

**路径参数**:
- `id` - 会话 ID（字符串）

**请求示例**:
```bash
curl -X DELETE http://localhost:37777/api/sessions/session-123
```

**响应示例**:
```json
{
  "id": "session-123",
  "ended": true
}
```

---

### 摘要管理

#### POST /api/summaries

为会话生成摘要。

**请求体**:
```json
{
  "session_id": "session-123",
  "levels": ["brief", "detailed"]
}
```

**字段说明**:

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话 ID |
| `levels` | array | ❌ | 摘要级别（可选：brief/detailed） |

**响应示例**:
```json
{
  "id": "summary-456",
  "session_id": "session-123",
  "summary": "会话的智能生成摘要..."
}
```

**摘要级别**:
- `brief` - 简要摘要（1-2 句话）
- `detailed` - 详细摘要（包含关键点和结论）

---

#### GET /api/summaries/{id}

获取指定摘要的详情。

**路径参数**:
- `id` - 摘要 ID（字符串）

**请求示例**:
```bash
curl http://localhost:37777/api/summaries/summary-456
```

**响应示例**:
```json
{
  "id": "summary-456",
  "session_id": "session-123",
  "content": "会话的完整摘要内容...",
  "created_at": "2026-02-09T13:00:00Z"
}
```

**状态码**:
- `200 OK` - 成功获取
- `404 Not Found` - 摘要不存在

---

## MCP 协议

ClaudeMem 通过 MCP（模型上下文协议）与 Claude Code 集成。以下是 MCP 协议的完整参考。

**MCP 协议版本**: 2025-03-26
**传输方式**: JSON-RPC 2.0 over stdio
**详细文档**: 参见 [MCP 集成指南](./06-mcp-integration.md)

---

### MCP 工具

MCP 提供 4 个工具（Tools）：

#### 1. __IMPORTANT

**工作流程指南工具（元工具）**

**用途**: 指导正确的 3 层搜索工作流程

**输入参数**: 无

**输出**: 工作流程说明文本

**工作流程**:
1. **搜索** - 使用 `search` 获取索引（含 ID）
2. **时间线** - 使用 `timeline` 获取上下文
3. **获取详情** - 使用 `get_observations` 批量获取完整内容

**为什么这样做**: 10x token 节省，避免获取不必要的完整内容

---

#### 2. search

**步骤 1: 搜索记忆**

**用途**: 根据关键词、项目、类型等搜索记忆，返回结果索引（含 ID）

**输入参数**:

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `query` | string | ❌ | null | 搜索关键词 |
| `limit` | number | ❌ | 20 | 最大结果数 |
| `project` | string | ❌ | null | 按项目过滤 |
| `type` | string | ❌ | null | 按记忆类型过滤 |
| `obs_type` | string | ❌ | null | 按观察类型过滤 |
| `dateStart` | string | ❌ | null | 开始日期（ISO 8601） |
| `dateEnd` | string | ❌ | null | 结束日期（ISO 8601） |
| `offset` | number | ❌ | 0 | 跳过的结果数 |
| `orderBy` | string | ❌ | "date" | 排序字段（date/relevance） |

**输出**: 搜索结果表格（ID + 内容预览）

**示例**:
```json
{
  "query": "API 认证",
  "limit": 10,
  "project": "my-project"
}
```

---

#### 3. timeline

**步骤 2: 获取时间线上下文**

**用途**: 获取某个 ID 附近的上下文（前后观察记录）

**输入参数**:

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `anchor` | string | ✅ | - | 锚点 ID（中心观察记录） |
| `depth_before` | number | ❌ | 3 | 向前获取的记录数 |
| `depth_after` | number | ❌ | 3 | 向后获取的记录数 |

**输出**: 按时间排序的上下文观察记录

**示例**:
```json
{
  "anchor": "obs-123",
  "depth_before": 5,
  "depth_after": 5
}
```

---

#### 4. get_observations

**步骤 3: 批量获取完整观察记录**

**用途**: 根据多个 ID 批量获取完整的观察记录内容

**⚠️ 重要**: 始终批量获取（2+ 个 ID），不要逐个获取

**输入参数**:

| 参数 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `ids` | array | ✅ | - | 观察 ID 列表 |

**输出**: 完整的观察记录内容

**示例**:
```json
{
  "ids": ["obs-123", "obs-456", "obs-789"]
}
```

---

### MCP 资源

MCP 提供 2 个资源（Resources）：

#### 1. sessions://

**列出所有会话**

**URI**: `sessions://`

**输出**: 会话列表（JSON 格式）

**示例**:
```json
{
  "sessions": [
    {
      "id": "session-1",
      "project": "my-project",
      "status": "active",
      "created_at": "2026-02-09T12:00:00Z"
    }
  ]
}
```

---

#### 2. sessions://{id}

**获取指定会话详情**

**URI**: `sessions://session-123`

**输出**: 会话详情（JSON 格式）

**示例**:
```json
{
  "id": "session-123",
  "project": "my-project",
  "user_prompt": "用户的目标",
  "status": "active",
  "observation_count": 25
}
```

---

#### 3. summaries://

**列出所有摘要**

**URI**: `summaries://`

**输出**: 摘要列表（JSON 格式）

**示例**:
```json
{
  "summaries": [
    {
      "id": "summary-1",
      "session_id": "session-123",
      "created_at": "2026-02-09T13:00:00Z"
    }
  ]
}
```

---

#### 4. summaries://{id}

**获取指定摘要详情**

**URI**: `summaries://summary-456`

**输出**: 摘要内容（JSON 格式）

**示例**:
```json
{
  "id": "summary-456",
  "session_id": "session-123",
  "content": "会话摘要...",
  "created_at": "2026-02-09T13:00:00Z"
}
```

---

### MCP 提示模板

MCP 提供 4 个提示模板（Prompts）：

#### 1. summarize

**生成会话摘要**

**参数**:
- `session_id` - 会话 ID（可选，默认当前会话）

**用途**: 为会话生成智能摘要，提取关键点和结论

---

#### 2. search-help

**搜索辅助提示**

**参数**: 无

**用途**: 提供搜索最佳实践和工作流程指导

---

#### 3. session-context

**获取会话上下文**

**参数**:
- `depth` - 上下文深度（可选，默认 10）

**用途**: 快速获取当前会话的最近上下文

---

#### 4. code-analysis

**代码分析提示**

**参数**: 无

**用途**: 针对代码开发场景的专用分析提示

---

## 数据模型

### Observation（观察记录）

```typescript
{
  id: string;              // 唯一标识
  session_id: string;      // 所属会话
  timestamp: string;       // ISO 8601 时间戳
  observation_type: string;// 观察类型
  content: string;         // 内容
  metadata?: object;       // 元数据（可选）
}
```

**观察类型**:
- `user_message` - 用户消息
- `assistant_message` - 助手消息
- `tool_use` - 工具使用
- `tool_result` - 工具结果
- `system` - 系统事件
- `other` - 其他

---

### Session（会话）

```typescript
{
  id: string;              // 唯一标识
  project: string;         // 项目名称
  user_prompt: string;     // 用户初始提示
  status: string;          // 状态：active/completed
  started_at: string;      // ISO 8601 开始时间
  observation_count: number;// 观察记录数量
}
```

---

### Summary（摘要）

```typescript
{
  id: string;              // 唯一标识
  session_id: string;      // 所属会话
  content: string;         // 摘要内容
  created_at: string;      // ISO 8601 创建时间
}
```

---

### Memory（记忆）

```typescript
{
  id: string;              // 唯一标识
  memory_type: string;     // 类型：bugfix/feature/refactor/change/discovery/decision
  content: string;         // 记忆内容
  tags: string[];          // 标签
  created: string;         // ISO 8601 创建时间
}
```

**记忆类型**:
- `bugfix` - Bug 修复
- `feature` - 新功能
- `refactor` - 重构
- `change` - 变更
- `discovery` - 发现
- `decision` - 决策

---

## 错误处理

### HTTP 状态码

| 状态码 | 说明 | 示例场景 |
|--------|------|----------|
| `200 OK` | 请求成功 | 获取数据成功 |
| `400 Bad Request` | 请求参数无效 | 缺少必填字段 |
| `404 Not Found` | 资源不存在 | ID 不存在 |
| `500 Internal Server Error` | 服务器错误 | 内部错误 |

### 错误响应格式

```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "请求参数验证失败",
    "details": {
      "field": "session_id",
      "reason": "不能为空"
    }
  }
}
```

### 常见错误代码

| 代码 | 说明 | 解决方案 |
|------|------|----------|
| `VALIDATION_ERROR` | 参数验证失败 | 检查请求参数格式 |
| `NOT_FOUND` | 资源不存在 | 确认 ID 正确 |
| `STORAGE_ERROR` | 存储错误 | 检查存储文件权限 |
| `INTERNAL_ERROR` | 内部错误 | 查看日志或提交 issue |

---

## 使用示例

### 完整的 REST API 工作流

```bash
# 1. 创建会话
SESSION_ID=$(curl -s -X POST http://localhost:37777/api/sessions \
  -H "Content-Type: application/json" \
  -d '{"project":"demo","user_prompt":"测试会话"}' \
  | jq -r '.id')

echo "会话 ID: $SESSION_ID"

# 2. 创建观察记录
curl -X POST http://localhost:37777/api/observations \
  -H "Content-Type: application/json" \
  -d "{
    \"session_id\": \"$SESSION_ID\",
    \"timestamp\": \"$(date -u +%Y-%m-%dT%H:%M:%SZ)\",
    \"observation_type\": \"user_message\",
    \"content\": \"这是一条测试消息\"
  }"

# 3. 搜索观察记录
curl -X POST http://localhost:37777/api/search \
  -H "Content-Type: application/json" \
  -d '{
    "query": "测试",
    "limit": 10
  }'

# 4. 获取时间线
curl http://localhost:37777/api/timeline/$SESSION_ID

# 5. 生成摘要
curl -X POST http://localhost:37777/api/summaries \
  -H "Content-Type: application/json" \
  -d "{\"session_id\":\"$SESSION_ID\"}"
```

---

### MCP 工作流（在 Claude Code 中）

```
# 步骤 1: 搜索相关记忆
使用 search 工具：
- query: "API 认证问题"
- limit: 20
- project: "current-project"

→ 返回 20 个结果（含 ID）


# 步骤 2: 获取感兴趣的上下文
使用 timeline 工具：
- anchor: "obs-123"（从搜索结果中选择）
- depth_before: 3
- depth_after: 3

→ 返回 obs-123 前后的 7 条观察记录


# 步骤 3: 批量获取完整内容
使用 get_observations 工具：
- ids: ["obs-120", "obs-123", "obs-125", "obs-130"]

→ 返回这 4 条记录的完整内容
```

**⚠️ 重要**: 不要跳过步骤 1 和 2，直接获取所有完整内容。这会浪费 10x tokens。

---

## OpenAPI 规范

完整的 OpenAPI 3.0 规范可通过以下端点获取：

```bash
curl http://localhost:37777/api-docs/openapi.json
```

该规范包含所有 API 端点、请求/响应格式、数据模型定义，可用于：
- 生成客户端 SDK
- API 文档生成
- 自动化测试
- Postman/Swagger 导入

---

## 相关文档

- [安装指南](./01-installation.md) - 服务器安装和配置
- [快速开始](./02-quickstart.md) - 5 分钟上手教程
- [架构说明](./03-architecture.md) - 系统架构详解
- [CLI 命令参考](./04-cli-reference.md) - 命令行工具使用
- [MCP 集成指南](./06-mcp-integration.md) - MCP 协议详解
- [故障排查](./10-troubleshooting.md) - 常见问题解决

---

## 版本历史

### v0.1.0 (2026-02-09)

**RESTful API**:
- ✅ 健康检查和监控端点
- ✅ 观察记录 CRUD 操作
- ✅ 混合搜索（关键词 + 向量）
- ✅ 会话管理
- ✅ 摘要生成

**MCP 协议**:
- ✅ 4 个工具（__IMPORTANT/search/timeline/get_observations）
- ✅ 2 个资源（sessions/summaries）
- ✅ 4 个提示模板（summarize/search-help/session-context/code-analysis）
- ✅ 100% 符合 MCP 2025-03-26 规范

---

**文档版本**: v0.1.0
**最后更新**: 2026-02-09
**维护者**: ClaudeMem Team
