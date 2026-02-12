# ClaudeMem Rust - 快速开始指南

## 🚀 5 分钟快速体验

### 1. 编译项目

```bash
cd claudemem-rust
cargo build --release
```

### 2. 启动服务器

```bash
cargo run --release --bin claudemem-server
```

服务器将在 `http://localhost:3000` 启动

### 3. 访问 Web UI

在浏览器中打开:
```
http://localhost:3000/static/index.html
```

---

## 📱 Web UI 功能演示

### 创建新 Session

1. 点击 "New Session" 按钮
2. 填写项目名称和初始提示
3. 点击 "Create Session"
4. 新 Session 将自动出现在列表中 (SSE 实时更新)

### 查看 Timeline

1. 点击任意 Session 卡片
2. 查看 Timeline 可视化
3. 颜色编码:
   - 🟢 绿色 = 用户消息
   - 🔵 蓝色 = 助手消息
   - 🟠 橙色 = 工具调用

### 搜索记忆

1. 切换到 "Search" 标签
2. 输入搜索关键词
3. 查看搜索结果和相关度评分

### 查看统计

1. 切换到 "Statistics" 标签
2. 查看总会话数、总观察数、Daemon 状态

---

## 🔌 API 测试

### 健康检查

```bash
curl http://localhost:3000/health
# {"status":"ok","version":"0.1.0"}
```

### 创建 Session

```bash
curl -X POST http://localhost:3000/api/sessions \
  -H "Content-Type: application/json" \
  -d '{"project":"test-project","user_prompt":"Hello ClaudeMem"}'
```

### 创建 Observation

```bash
curl -X POST http://localhost:3000/api/observations \
  -H "Content-Type: application/json" \
  -d '{
    "session_id": "sess-YOUR-SESSION-ID",
    "timestamp": "2026-02-12T12:00:00Z",
    "observation_type": "user_message",
    "content": "This is a test message"
  }'
```

### 搜索

```bash
curl -X POST http://localhost:3000/api/search \
  -H "Content-Type: application/json" \
  -d '{"query":"test","limit":10}'
```

### SSE 实时事件流

```bash
curl -N http://localhost:3000/api/events
# 保持连接，实时接收事件
```

---

## 🧪 测试 SSE 实时更新

### 终端 1: 监听 SSE 事件

```bash
curl -N http://localhost:3000/api/events
```

### 终端 2: 创建 Observation

```bash
curl -X POST http://localhost:3000/api/observations \
  -H "Content-Type: application/json" \
  -d '{
    "session_id": "sess-test",
    "timestamp": "2026-02-12T12:00:00Z",
    "observation_type": "user_message",
    "content": "Testing SSE"
  }'
```

### 结果

终端 1 将收到实时事件:
```
data: {"type":"observation_created","id":"obs-xxx","session_id":"sess-test",...}
```

---

## 📦 目录结构

```
claudemem-rust/
├── claudemem-api/          # HTTP API + Web UI
│   ├── static/             # Web UI 静态文件
│   │   ├── index.html      # 主页面
│   │   ├── style.css       # 样式
│   │   ├── app.js          # 应用逻辑
│   │   └── README.md       # Web UI 文档
│   └── src/
│       ├── events.rs       # SSE 事件系统
│       ├── handlers.rs     # API 处理器
│       └── routes.rs       # 路由配置
├── claudemem-plugin/       # Plugin 系统
│   └── src/
│       └── setup.rs        # Setup Hook
├── mem3.md                 # 功能对比分析
└── P0_IMPLEMENTATION_REPORT.md  # 实现报告
```

---

## 🎓 学习资源

- **Web UI 文档**: `claudemem-api/static/README.md`
- **功能分析**: `mem3.md`
- **实现报告**: `P0_IMPLEMENTATION_REPORT.md`
- **API 文档**: 访问 `http://localhost:3000/api-docs/openapi.json`

---

## ❓ 常见问题

### Q: Web UI 无法访问？

检查服务器是否正常启动:
```bash
curl http://localhost:3000/health
```

### Q: SSE 连接断开？

SSE 会自动重连，检查:
- 服务器是否运行
- 网络连接是否稳定
- 浏览器控制台是否有错误

### Q: Session 列表为空？

创建新 Session:
- 点击 "New Session" 按钮
- 填写表单并提交

### Q: 如何查看 Daemon 状态？

访问统计页面:
- 切换到 "Statistics" 标签
- 查看 "Daemon Status" 指标

---

## 🎯 下一步

1. **探索 Web UI**: 尝试所有功能 (Sessions, Timeline, Search, Stats)
2. **测试 API**: 使用 curl 或 Postman 测试所有端点
3. **集成到项目**: 查看 MCP 和 Plugin 文档
4. **贡献代码**: 查看 mem3.md 了解待实现功能

---

**享受 ClaudeMem Rust! 🎉**
