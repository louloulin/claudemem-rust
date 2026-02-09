# P1+P2 Clippy警告修复进度

**日期**: 2026-02-09
**分支**: fix/code-quality-phase1

## P1警告清单 (14个)

### claudemem-core/src/handlers.rs
- [ ] Line 213: `event_bus`字段在`ContextBuilderHandler`中未使用
  - **分析**: 字段存储但从未读取
  - **决策**: 使用`#[expect(dead_code)]`标记为预留代码
  - **理由**: 可能用于未来事件发布功能

### claudemem-context/src/builder.rs
- [ ] Line 13: `calculator`字段在`ContextBuilder`中未使用
  - **分析**: 字段初始化但从未读取
  - **决策**: 使用`#[expect(dead_code)]`标记
  - **理由**: Token计算器,可能用于未来token限制功能

### claudemem-mcp/src/server.rs
- [ ] `call_daemon_api`方法未使用
  - **分析**: GET方法从未调用
  - **决策**: 移除该方法(POST版本`call_daemon_api_post`在使用)
  - **理由**: 无用代码,保持清洁

### claudemem-store/src/*.rs
- [ ] 3个dead_code警告(文件未使用字段)
  - **决策**: 审查后决定移除或标记

### 其他crates的variant和字段
- [ ] 约7个未使用的variant/字段
  - **决策**: 逐个审查

## P2警告清单 (8个)

### sort_by → sort_by_key优化 (7个)
- [ ] claudemem-core/src/hooks.rs:300
- [ ] claudemem-core/src/hooks.rs:312
- [ ] claudemem-store/src/*.rs: 约5处
- [ ] claudemem-context/src/sections/timeline.rs:209

### 冗余代码 (1个)
- [ ] 冗余闭包/导入

## 实施策略

1. **Phase 1**: 自动修复所有P2优化警告(最安全)
2. **Phase 2**: 手动修复P1 dead_code警告(需要判断)
3. **Phase 3**: 验证和测试
4. **Phase 4**: 文档更新

## 当前进度
- [x] 准备阶段完成
- [ ] Phase 1: P2自动修复
- [ ] Phase 2: P1手动修复
- [ ] Phase 3: 验证
- [ ] Phase 4: 文档
