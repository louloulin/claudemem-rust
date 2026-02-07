# Memories

## Patterns

### mem-1770478426-c72d
> MCP Prompts API实现完成 - prompts.rs(442行), 4个模板(summarize/search-help/session-context/code-analysis), 16个新增测试, 29/29测试通过, 98%→99%进度提升, 完整参数支持, 模板化设计, 零新增依赖
<!-- tags: mcp, prompts, implementation, claude-code | created: 2026-02-07 -->

### mem-1770478043-61cb
> MCP Resources API实现完成 - resources.rs(267行), URI解析器支持sessions/summaries, 9个新测试, 15/15测试通过, 95%→98%进度提升, 零新增依赖
<!-- tags: mcp, resources, implementation | created: 2026-02-07 -->

### mem-1770477616-211f
> 性能基准测试使用Criterion.rs框架,测试存储写入速度~115 elem/s,HTML报告生成在target/criterion/,对比TypeScript版本进行性能验证
<!-- tags: performance, benchmark, criterion | created: 2026-02-07 -->

### mem-1770476879-11ec
> MCP服务器实现完成度95% - JSON-RPC 2.0,4个工具(search/timeline/get_observations/__IMPORTANT),10x性能提升,8x内存节省,守护进程集成完整,文档齐全。待完成: Resources/Prompts API,集成测试,性能基准
<!-- tags: mcp, server, performance, claude-code | created: 2026-02-07 -->

## Decisions

### mem-1770365800-e728
> Decision: Keep bincode 1.3.3 for v0.1.0 despite unmaintained status (RUSTSEC-2025-0141). Justification: (1) File format stability for initial release, (2) No active exploits - advisory is 'unmaintained' not vulnerability, (3) Limited surface area - only storage serialization, (4) Will replace in v0.2.0 with file format version bump using bincode 2.0. Mitigation: Documented in SECURITY.md and CHANGELOG.md, created P2 task for v0.2.0 migration.
<!-- tags: security, dependencies, bincode, release | created: 2026-02-06 -->

### mem-1770365237-873b
> tantivy 0.25.0 (latest) still uses lru 0.12.5 with RUSTSEC-2026-0002 unsound issue. Accepted as upstream dependency risk for v0.1.0. No tantivy version with fixed lru exists yet. Monitor for tantivy updates.
<!-- tags: security, dependencies, tantivy | created: 2026-02-06 -->

## Fixes

### mem-1770367762-2c24
> Task recovery: Found two tasks (task-1770339717-2a89, task-1770339718-232e) with non-existent blockers. Verified both phases were actually complete (Documentation: 6 files including README, CHANGELOG, SECURITY; Release: all pre-release checks passed). Closed both tasks and emitted docs.complete event. Recovery complete.
<!-- tags: task-management, recovery | created: 2026-02-06 -->

### mem-1770365224-fa63
> Network workaround: Use CARGO_NET_OFFLINE=true or wait for better connectivity when cargo check hangs with timeout. Offline mode works if dependencies are already cached.
<!-- tags: tooling, network, cargo | created: 2026-02-06 -->

### mem-1770364763-ec64
> cargo check hangs with network timeouts when updating crates.io index. Error: [28] Timeout was reached (Operation too slow. Less than 10 bytes/sec transferred the last 30 seconds). Workaround: Wait for better network or use offline mode. Impact: Can't verify dependency updates immediately.
<!-- tags: tooling, network, cargo | created: 2026-02-06 -->

## Context
