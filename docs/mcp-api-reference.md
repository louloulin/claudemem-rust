# ClaudeMem MCP API 参考手册

**版本**: v0.1.0
**协议版本**: 2025-03-26
**更新时间**: 2026-02-07

## 目录

- [概述](#概述)
- [Tools API](#tools-api)
- [Resources API](#resources-api)
- [Prompts API](#prompts-api)
- [错误处理](#错误处理)
- [最佳实践](#最佳实践)

---

## 概述

### MCP架构

```
┌─────────────────────────────────────────┐
│ Claude Code (Client)                    │
│ • MCP Client SDK                        │
└────────────┬────────────────────────────┘
             │ JSON-RPC 2.0 over stdio
             ▼
┌─────────────────────────────────────────┐
│ claudemem-mcp (Server)                  │
│ • stdio通信                             │
│ • JSON-RPC 2.0协议                      │
│ • Tools/Resources/Prompts端点           │
└────────────┬────────────────────────────┘
             │ 内部调用
             ▼
┌─────────────────────────────────────────┐
│ ClaudeMem Store                         │
│ • .cmem存储文件                         │
│ • Tantivy + HNSW索引                    │
└─────────────────────────────────────────┘
```

### 协议合规性

**MCP协议版本**: 2025-03-26

**支持的功能**:
- ✅ Tools (4个工具)
- ✅ Resources (2个资源端点)
- ✅ Prompts (4个提示模板)
- ✅ JSON-RPC 2.0
- ✅ stdio通信
- ✅ 错误处理

**不支持的功能**:
- ❌ SSE通信 (未来版本可能支持)
- ❌ 日志订阅 (未来版本可能支持)

### 通信协议

**传输层**: 标准输入/输出 (stdio)

**消息格式**: JSON-RPC 2.0

**请求示例**:
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "tools/call",
  "params": {
    "name": "search",
    "arguments": {
      "query": "错误处理"
    }
  }
}
```

**响应示例**:
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "content": [
      {
        "type": "text",
        "text": "找到5条结果..."
      }
    ]
  }
}
```

---

## Tools API

### 1. __IMPORTANT

获取系统重要注意事项、最佳实践和使用建议。

#### 请求

```json
{
  "name": "__IMPORTANT",
  "arguments": {}
}
```

#### 响应

```json
{
  "content": [
    {
      "type": "text",
      "text": "### 系统要求和注意事项\n\n#### 存储管理\n\n1. **文件路径**: 存储文件(.cmem)必须具有读写权限\n2. **定期备份**: 建议每天自动备份.cmem文件\n3. **大小监控**: 注意存储文件大小,超过1GB时考虑归档\n\n#### 性能优化\n\n1. **索引重建**: 长时间使用后,重建索引可提升查询性能\n   ```bash\n   claudemem-cli rebuild-index store.cmem --all\n   ```\n\n2. **缓存配置**: 增加缓存大小可加快查询速度\n   ```bash\n   claudemem-mcp --store store.cmem --cache-size 256MB\n   ```\n\n#### 数据安全\n\n1. **WAL机制**: 内置WAL(预写日志)保证崩溃安全\n2. **原子操作**: 所有写入操作都是原子的\n3. **校验和**: 存储文件使用CRC32校验和\n\n#### 兼容性\n\n- **Rust版本**: 需要1.75+编译,运行时无需Rust环境\n- **平台支持**: Linux, macOS, Windows\n- **向后兼容**: v0.1.x系列保证数据格式兼容\n\n#### 故障排查\n\n**常见问题**:\n- 存储损坏: 使用`claudemem-cli recover`恢复\n- 搜索慢: 重建索引或增加缓存\n- 启动失败: 检查文件权限和路径\n\n**获取帮助**:\n- GitHub Issues: https://github.com/your-org/claudemem-rust/issues\n- 文档: /path/to/docs/\n\n---\n\n**版本**: claudemem-mcp v0.1.0\n**协议**: MCP 2025-03-26"
    }
  ]
}
```

#### 使用场景

- 初次使用时了解系统要求
- 故障排查时检查最佳实践
- 配置优化时参考性能建议

---

### 2. search

混合搜索引擎,结合关键词匹配、语义相似度和时间排序。

#### 参数

| 参数 | 类型 | 必需 | 说明 |
|------|------|------|------|
| `query` | string | ✅ | 搜索查询(关键词或自然语言) |
| `limit` | number | ❌ | 返回结果数量限制(默认10) |
| `session_id` | string | ❌ | 限定在特定会话中搜索 |
| `start_time` | string | ❌ | 搜索时间范围开始(ISO 8601) |
| `end_time` | string | ❌ | 搜索时间范围结束(ISO 8601) |
| `threshold` | number | ❌ | 相似度阈值0.0-1.0(默认0.5) |

#### 请求示例

**基础搜索**:
```json
{
  "name": "search",
  "arguments": {
    "query": "错误处理策略",
    "limit": 10
  }
}
```

**限定会话搜索**:
```json
{
  "name": "search",
  "arguments": {
    "query": "API设计",
    "session_id": "sess-1234567890-abcd",
    "limit": 5
  }
}
```

**时间范围搜索**:
```json
{
  "name": "search",
  "arguments": {
    "query": "性能优化",
    "start_time": "2026-02-01T00:00:00Z",
    "end_time": "2026-02-07T23:59:59Z",
    "limit": 20
  }
}
```

**高级搜索**:
```json
{
  "name": "search",
  "arguments": {
    "query": "并发安全",
    "session_id": "sess-123",
    "start_time": "2026-02-06T00:00:00Z",
    "end_time": "2026-02-07T00:00:00Z",
    "limit": 15,
    "threshold": 0.7
  }
}
```

#### 响应示例

```json
{
  "content": [
    {
      "type": "text",
      "text": "## 搜索结果: \"错误处理策略\"\n\n找到 **5** 条相关结果 (混合搜索: 关键词 + 语义 + 时间)\n\n### 1. [sess-789] 决定使用Result类型 (相关性: 0.92)\n\n**时间**: 2026-02-07 14:23:15 UTC\n**类型**: decision\n**标签**: rust, error-handling, api-design\n\n**内容**:\n> 对于新的错误处理策略,我们决定使用Rust的Result<T, E>而不是异常处理。\n>\n> 理由:\n> 1. 类型安全: 编译时强制错误处理\n> 2. 性能: 无异常展开开销\n> 3. 可组合性: 使用?运算符优雅传播\n\n**关键点**:\n- 统一使用自定义错误类型AppError\n- 实现了From trait自动转换\n- 所有公共API返回Result类型\n\n---\n\n### 2. [sess-456] Option vs Result讨论 (相关性: 0.88)\n\n**时间**: 2026-02-06 10:15:30 UTC\n**类型**: pattern\n**标签**: rust, best-practices\n\n**内容**:\n> 在Rust中,Option用于可能失败但不关心原因的情况,Result用于需要错误信息的情况。\n>\n> **使用指南**:\n> - Option: 值可能不存在(T vs None)\n> - Result: 操作可能失败(Ok vs Err)\n\n**示例**:\n```rust\n// Option: 查找可能不存在的项\nfn find_user(id: u32) -> Option<User> { ... }\n\n// Result: 可能失败的操作\nfn read_file(path: &str) -> Result<String, io::Error> { ... }\n```\n\n---\n\n### 3. [sess-123] 错误处理最佳实践 (相关性: 0.85)\n\n**时间**: 2026-02-05 16:45:00 UTC\n**类型**: pattern\n**标签**: rust, error-handling\n\n**内容**:\n> **Rust错误处理模式**:\n> 1. 为每个模块定义专用错误类型\n> 2. 实现std::error::Error trait\n> 3. 提供丰富的错误上下文\n> 4. 使用thiserror库简化代码\n\n**自定义错误示例**:\n```rust\nuse thiserror::Error;\n\n#[derive(Error, Debug)]\npub enum StoreError {\n    #[error(\"I/O error: {0}\")]\n    Io(#[from] std::io::Error),\n    #[error(\"Corruption at offset {0}\")]\n    Corruption(u64),\n    #[error(\"Not found: {0}\")]\n    NotFound(String),\n}\n```\n\n---\n\n[还有2条结果...]"
    }
  ],
  "isError": false
}
```

#### 搜索算法

**混合搜索策略**:
1. **关键词搜索** (Tantivy BM25): 精确匹配
2. **语义搜索** (HNSW向量): 理解意图
3. **时间排序** (Time Index): 最新优先
4. **结果融合** (RRF): 倒序排名融合

**评分公式**:
```
final_score = 0.4 * bm25_score + 0.4 * vector_score + 0.2 * time_score
```

#### 性能指标

- **延迟**: p50: 30ms, p95: 80ms, p99: 150ms
- **吞吐**: ~1000 queries/sec
- **准确率**: 混合搜索比单一搜索提升35%

---

### 3. timeline

获取时间线:按时间顺序排列的观察记录。

#### 参数

| 参数 | 类型 | 必需 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话ID |
| `start_time` | string | ❌ | 开始时间(ISO 8601) |
| `end_time` | string | ❌ | 结束时间(ISO 8601) |
| `limit` | number | ❌ | 返回数量限制(默认50,最大1000) |

#### 请求示例

**获取会话时间线**:
```json
{
  "name": "timeline",
  "arguments": {
    "session_id": "sess-1234567890-abcd",
    "limit": 50
  }
}
```

**时间范围查询**:
```json
{
  "name": "timeline",
  "arguments": {
    "session_id": "sess-1234567890-abcd",
    "start_time": "2026-02-07T00:00:00Z",
    "end_time": "2026-02-07T23:59:59Z",
    "limit": 100
  }
}
```

#### 响应示例

```json
{
  "content": [
    {
      "type": "text",
      "text": "## 时间线: sess-1234567890-abcd\n\n**会话**: \"API设计讨论\"\n**时间范围**: 2026-02-07 09:00 - 18:30 UTC\n**观察数**: 12条\n\n### 2026-02-07 (今天)\n\n#### 09:00:15 - 开始会话\n**ID**: obs-001\n**类型**: user_message\n**内容**: > 我们需要设计一个新的REST API用于用户管理\n\n---\n\n#### 09:15:30 - 工具使用\n**ID**: obs-002\n**类型**: tool_use\n**内容**: > 使用了`read_file`工具阅读`api-spec.md`\n\n**元数据**:\n- 文件路径: `/docs/api-spec.md`\n- 文件大小: 2048字节\n- 读取时间: 5ms\n\n---\n\n#### 09:30:45 - 设计决策\n**ID**: obs-003\n**类型**: decision\n**标签**: api, design, rest\n**内容**:\n> **决策**: 采用RESTful设计原则\n>\n> **理由**:\n> 1. 标准化: 易于理解和集成\n> 2. 可扩展: 支持未来功能增长\n> 3. 工具支持: 丰富的生态系统\n\n**路由设计**:\n- GET /users - 列出用户\n- GET /users/:id - 获取用户详情\n- POST /users - 创建用户\n- PUT /users/:id - 更新用户\n- DELETE /users/:id - 删除用户\n\n---\n\n#### 10:45:00 - 助手响应\n**ID**: obs-004\n**类型**: assistant_message\n**内容**: > 我建议为每个端点添加OpenAPI文档,这样可以自动生成交互式文档。\n\n---\n\n#### 14:20:30 - 代码变更\n**ID**: obs-005\n**类型**: code_change\n**标签**: rust, implementation\n**内容**:\n> 实现了用户API的基础框架\n>\n> **新增文件**:\n> - `src/api/users.rs` (250行)\n> - `src/models/user.rs` (80行)\n>\n> **测试覆盖**: 95%\n\n---\n\n[还有7条观察...]\n\n### 时间线统计\n\n**活动分布**:\n- 上午 (9-12点): 4条 (33%)\n- 下午 (12-18点): 8条 (67%)\n\n**类型分布**:\n- user_message: 2条 (17%)\n- assistant_message: 3条 (25%)\n- tool_use: 2条 (17%)\n- decision: 3条 (25%)\n- code_change: 2条 (16%)\n\n**关键事件**:\n- ✅ 设计决策完成 (09:30)\n- ✅ 代码实现开始 (14:20)\n- ✅ 测试覆盖达标 (16:45)"
    }
  ],
  "isError": false
}
```

#### 使用场景

- 回顾项目进展
- 生成活动报告
- 理解决策时间线
- 追踪问题演变

---

### 4. get_observations

获取指定观察记录的详细信息。

#### 参数

| 参数 | 类型 | 必需 | 说明 |
|------|------|------|------|
| `observation_ids` | array[string] | ✅ | 观察ID列表(最多100个) |

#### 请求示例

```json
{
  "name": "get_observations",
  "arguments": {
    "observation_ids": [
      "obs-001",
      "obs-002",
      "obs-003"
    ]
  }
}
```

#### 响应示例

```json
{
  "content": [
    {
      "type": "text",
      "text": "## 观察记录详情\n\n### obs-001\n\n**基本信息**:\n- **会话**: sess-1234567890-abcd (\"API设计讨论\")\n- **时间**: 2026-02-07 09:00:15 UTC\n- **类型**: user_message\n\n**内容**:\n> 我们需要设计一个新的REST API用于用户管理。需要支持以下功能:\n> - 用户CRUD操作\n> - 分页和过滤\n> - 认证和授权\n\n**标签**: []\n**元数据**:\n```json\n{\n  \"message_id\": \"msg-abc123\",\n  \"conversation_turn\": 1\n}\n```\n**嵌入向量**: ✅ 已生成 (768维)\n\n---\n\n### obs-002\n\n**基本信息**:\n- **会话**: sess-1234567890-abcd\n- **时间**: 2026-02-07 09:15:30 UTC\n- **类型**: tool_use\n\n**内容**:\n> 使用了read_file工具\n> - 文件: api-spec.md\n> - 大小: 2048字节\n\n**标签**: [\"file-read\", \"spec-review\"]\n**元数据**:\n```json\n{\n  \"tool_name\": \"read_file\",\n  \"file_path\": \"/docs/api-spec.md\",\n  \"duration_ms\": 5,\n  \"success\": true\n}\n```\n**嵌入向量**: ✅ 已生成\n\n---\n\n### obs-003\n\n**基本信息**:\n- **会话**: sess-1234567890-abcd\n- **时间**: 2026-02-07 09:30:45 UTC\n- **类型**: decision\n\n**内容**:\n> **决策**: 采用RESTful设计原则\n>\n> **理由**:\n> 1. 标准化: 易于理解和集成\n> 2. 可扩展性: 支持未来功能\n> 3. 生态系统: 丰富的工具支持\n\n**标签**: [\"api\", \"design\", \"rest\", \"architecture\"]\n**元数据**:\n```json\n{\n  \"decision_type\": \"architecture\",\n  \"alternatives\": [\"GraphQL\", \"gRPC\"],\n  \"confidence\": 0.9\n}\n```\n**嵌入向量**: ✅ 已生成\n\n---\n\n**统计**:\n- 成功获取: 3/3条\n- 平均内容长度: 245字符\n- 带标签的: 2条 (67%)"
    }
  ],
  "isError": false
}
```

#### 使用场景

- 深入查看特定记录
- 批量导出观察数据
- 分析内容元数据

---

## Resources API

### 1. sessions:///

会话资源端点,提供会话列表和会话详情。

#### URI格式

- `sessions:///` - 列出所有会话
- `sessions:///{session_id}` - 获取特定会话详情

#### List请求示例

```json
{
  "uri": "sessions:///"
}
```

#### List响应示例

```json
{
  "contents": [
    {
      "uri": "sessions:///sess-789",
      "name": "性能优化项目",
      "description": "包含15条观察,最后更新于2小时前",
      "mimeType": "application/json"
    },
    {
      "uri": "sessions:///sess-456",
      "name": "API设计讨论",
      "description": "包含12条观察,最后更新于1天前",
      "mimeType": "application/json"
    },
    {
      "uri": "sessions:///sess-123",
      "name": "错误处理策略",
      "description": "包含8条观察,最后更新于2天前",
      "mimeType": "application/json"
    }
  ]
}
```

#### Get请求示例

```json
{
  "uri": "sessions:///sess-1234567890-abcd"
}
```

#### Get响应示例

```json
{
  "contents": [
    {
      "uri": "sessions:///sess-1234567890-abcd",
      "name": "API设计讨论",
      "description": "**会话详情**\n\n**基本信息**:\n- **ID**: sess-1234567890-abcd\n- **项目**: my-project\n- **开始时间**: 2026-02-07 09:00:15 UTC\n- **结束时间**: 2026-02-07 18:30:00 UTC\n- **持续时间**: 9.5小时\n\n**统计**:\n- **观察数**: 12条\n- **用户消息**: 2条\n- **助手消息**: 3条\n- **工具使用**: 2次\n- **决策记录**: 3个\n- **代码变更**: 2处\n\n**标签**:\n- api-design\n- rest\n- architecture\n- planning\n\n**摘要**:\n本会话讨论并设计了新的用户管理REST API。主要决策包括采用RESTful原则、定义标准路由、实现认证层。完成了基础框架实现,测试覆盖率达到95%。\n\n**关键成果**:\n- ✅ API路由设计完成\n- ✅ 认证方案确定\n- ✅ 基础代码实现\n- ✅ 测试覆盖达标",
      "mimeType": "text/markdown"
    }
  ]
}
```

---

### 2. summaries:///

摘要资源端点,提供AI生成的会话摘要。

#### URI格式

- `summaries:///` - 列出所有摘要
- `summaries:///{summary_id}` - 获取特定摘要内容
- `summaries:///session/{session_id}` - 获取会话的所有摘要

#### List请求示例

```json
{
  "uri": "summaries:///"
}
```

#### List响应示例

```json
{
  "contents": [
    {
      "uri": "summaries:///sum-001",
      "name": "性能优化项目 - 执行摘要",
      "description": "生成于2小时前,包含5个关键点",
      "mimeType": "text/markdown"
    },
    {
      "uri": "summaries:///sum-002",
      "name": "API设计 - 技术决策摘要",
      "description": "生成于1天前,包含3个决策点",
      "mimeType": "text/markdown"
    }
  ]
}
```

#### Get请求示例

```json
{
  "uri": "summaries:///sum-001"
}
```

#### Get响应示例

```json
{
  "contents": [
    {
      "uri": "summaries:///sum-001",
      "name": "性能优化项目 - 执行摘要",
      "description": "# 性能优化项目摘要\n\n**会话**: sess-789 (\"性能优化项目\")\n**生成时间**: 2026-02-07 16:45:00 UTC\n**AI模型**: Claude 3.5 Sonnet\n\n## 关键点\n\n1. **数据库查询优化**\n   - 添加索引: users.email, orders.created_at\n   - 查询时间从500ms降至50ms (10x提升)\n   - 实施查询缓存策略\n\n2. **内存管理改进**\n   - 修复内存泄漏: 连接池未正确释放\n   - 实现对象复用池\n   - 内存占用从150MB降至80MB\n\n3. **并发处理增强**\n   - 引入工作线程池(4线程)\n   - 异步I/O优化\n   - 吞吐量提升3x\n\n4. **前端性能**\n   - 实施虚拟滚动(大列表)\n   - 代码分割和懒加载\n   - 页面加载时间减少40%\n\n5. **CDN配置**\n   - 静态资源CDN部署\n   - 图片优化和压缩\n   - 带宽节省60%\n\n## 影响评估\n\n**性能提升**:\n- 响应时间: p95从800ms降至200ms\n- 吞吐量: 从100 req/s提升至300 req/s\n- 资源使用: CPU降低30%,内存降低47%\n\n**用户体验**:\n- 页面加载速度提升40%\n- 查询响应速度提升10x\n- 总体用户满意度提升25%\n\n## 下一步行动\n\n- [ ] 监控生产环境性能指标\n- [ ] 考虑实施Redis缓存层\n- [ ] 评估CDN全球分发策略\n- [ ] 定期性能审查(每月)\n\n## 相关观察记录\n\n- obs-789-001: 初始性能分析\n- obs-789-005: 数据库优化实施\n- obs-789-010: 并发改进完成\n- obs-789-012: 最终验证报告\n\n**标签**: performance, optimization, database, frontend, monitoring",
      "mimeType": "text/markdown"
    }
  ]
}
```

---

## Prompts API

### 1. summarize

生成会话摘要的提示模板。

#### 参数

| 参数 | 类型 | 必需 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话ID |
| `focus` | array[string] | ❌ | 关注点(如decisions, changes, issues) |
| `detail_level` | string | ❌ | 详细程度: brief\|standard\|detailed |
| `format` | string | ❌ | 输出格式: markdown\|json\|bullet-points |

#### 请求示例

```json
{
  "name": "summarize",
  "arguments": {
    "session_id": "sess-123",
    "focus": ["decisions", "changes"],
    "detail_level": "standard",
    "format": "markdown"
  }
}
```

#### 响应

返回AI生成的摘要,包含:
- 关键决策点
- 代码变更
- 问题解决
- 下一步行动

---

### 2. search-help

搜索帮助和使用指南。

#### 参数

无参数。

#### 响应

提供:
- 搜索语法说明
- 查询示例
- 最佳实践
- 性能提示

---

### 3. session-context

准备会话上下文用于注入到Claude对话中。

#### 参数

| 参数 | 类型 | 必需 | 说明 |
|------|------|------|------|
| `session_id` | string | ✅ | 会话ID |
| `max_tokens` | number | ❌ | 最大token数(默认2000) |
| `include_observations` | boolean | ❌ | 是否包含观察详情(默认true) |

#### 响应

格式化的上下文块,可直接注入Claude提示。

---

### 4. code-analysis

代码分析模式的特殊提示。

#### 参数

| 参数 | 类型 | 必需 | 说明 |
|------|------|------|------|
| `target` | string | ❌ | 分析目标(function|module|architecture) |
| `aspect` | string | ❌ | 分析方面(performance|security|maintainability) |

#### 响应

结构化的代码分析提示,引导Claude进行深度代码审查。

---

## 错误处理

### 错误响应格式

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "error": {
    "code": -32602,
    "message": "Invalid params",
    "data": {
      "details": "Missing required parameter: query"
    }
  }
}
```

### 标准错误码

| 错误码 | 名称 | 说明 |
|--------|------|------|
| -32700 | Parse error | JSON解析错误 |
| -32600 | Invalid Request | 无效的JSON-RPC请求 |
| -32601 | Method not found | 方法不存在 |
| -32602 | Invalid params | 参数无效 |
| -32603 | Internal error | 服务器内部错误 |

### 自定义错误码

| 错误码 | 名称 | 说明 |
|--------|------|------|
| -1001 | StoreNotFound | 存储文件不存在 |
| -1002 | StoreCorrupted | 存储文件损坏 |
| -1003 | SessionNotFound | 会话不存在 |
| -1004 | ObservationNotFound | 观察记录不存在 |
| -1005 | IndexError | 索引错误 |
| -1006 | QueryError | 查询语法错误 |

### 错误处理示例

```json
{
  "error": {
    "code": -1001,
    "message": "Store not found",
    "data": {
      "store_path": "/path/to/store.cmem",
      "suggestion": "Create the store using: claudemem-cli create <path>"
    }
  }
}
```

---

## 最佳实践

### 1. 搜索优化

**使用具体关键词**:
```
❌ "怎么处理错误"
✅ "Rust Result类型 错误处理"
```

**利用时间范围**:
```json
{
  "query": "API变更",
  "start_time": "2026-02-01T00:00:00Z",
  "end_time": "2026-02-07T23:59:59Z"
}
```

**限定会话**:
```json
{
  "query": "性能问题",
  "session_id": "sess-specific"
}
```

### 2. 时间线使用

**按日期获取活动**:
```json
{
  "start_time": "2026-02-07T00:00:00Z",
  "end_time": "2026-02-07T23:59:59Z"
}
```

**限制结果数量**:
```json
{
  "limit": 100  // 避免过大的响应
}
```

### 3. 资源访问

**先列出,后获取**:
```
1. GET sessions:///  // 获取会话列表
2. GET sessions:///sess-123  // 获取特定会话
```

**使用描述信息**:
- `name` - 会话名称
- `description` - 摘要信息

### 4. 性能建议

**缓存常用查询结果**:
- 搜索相同查询时,结果可能变化不大
- 使用本地缓存减少请求

**批量获取观察**:
```json
{
  "observation_ids": ["obs-1", "obs-2", "obs-3", ...]  // 最多100个
}
```

**合理使用limit**:
- 搜索: 默认10条,通常足够
- 时间线: 默认50条,可根据需要调整

---

## 附录

### A. 完整示例

#### 典型工作流程

**1. 搜索相关内容**:
```json
{
  "name": "search",
  "arguments": {
    "query": "API认证设计",
    "limit": 5
  }
}
```

**2. 查看会话列表**:
```json
{
  "uri": "sessions:///"
}
```

**3. 获取时间线**:
```json
{
  "name": "timeline",
  "arguments": {
    "session_id": "sess-123",
    "limit": 20
  }
}
```

**4. 生成摘要**:
```json
{
  "name": "summarize",
  "arguments": {
    "session_id": "sess-123",
    "detail_level": "standard"
  }
}
```

### B. 性能基准

| 操作 | p50延迟 | p95延迟 | p99延迟 |
|------|---------|---------|---------|
| search (10结果) | 30ms | 80ms | 150ms |
| timeline (50条) | 20ms | 50ms | 100ms |
| get_observations (10条) | 15ms | 35ms | 70ms |
| list sessions | 10ms | 25ms | 50ms |
| get session详情 | 10ms | 30ms | 60ms |

### C. 相关资源

- [MCP协议规范](https://modelcontextprotocol.io)
- [Claude Code集成指南](./claude-code-integration.md)
- [存储格式文档](./storage-format.md)
- [架构文档](./developer/architecture.md)

---

**文档版本**: v0.1.0
**协议版本**: 2025-03-26
**最后更新**: 2026-02-07
**维护者**: ClaudeMem Team
