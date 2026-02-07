# ClaudeMem Rust 文档中心

**Version:** 0.1.0
**Status:** ✅ MCP Integration Complete
**Last Updated:** 2026-02-07

## 概述

ClaudeMem Rust是Claude-Mem的高性能Rust实现,为Claude Code提供智能记忆管理和上下文注入。**现已支持MCP (Model Context Protocol) 协议,可与Claude Code无缝集成!**

## 🚀 快速开始

### Claude Code用户 (推荐)

1. [Claude Code集成指南](claude-code-integration.md) - ⭐ **30秒配置MCP插件**
2. [MCP API参考手册](mcp-api-reference.md) - 完整API文档
3. [快速开始](user/quickstart.md) - 基础使用教程

### 从TypeScript迁移

1. [迁移指南](migration/migration-guide.md) - 迁移步骤
2. [数据迁移](migration/data-migration.md) - 数据转换
3. [API对比](migration/api-comparison.md) - API差异

### 开发者

1. [架构概览](developer/architecture.md) - 系统设计
2. [API文档](developer/api.md) - Rust API参考
3. [贡献指南](developer/contributing.md) - 开发工作流

## 文档结构

### ⭐ Claude Code集成 (NEW!)

- [Claude Code集成指南](claude-code-integration.md) - **完整MCP插件配置教程**
- [MCP API参考手册](mcp-api-reference.md) - **完整MCP API文档**

**MCP功能亮点**:
- 🔍 混合搜索 (关键词 + 语义 + 时间)
- 📅 时间线查询
- 📝 AI摘要生成
- 💡 上下文注入
- 🎯 4个Tools + 2个Resources + 4个Prompts

### 用户文档

- [安装指南](user/installation.md) - 系统要求和安装步骤
- [快速开始](user/quickstart.md) - 5分钟上手教程
- [配置参考](user/configuration.md) - 配置选项详解
- [Hook系统](user/hooks.md) - 事件驱动架构
- [CLI工具](user/cli.md) - 命令行工具完整指南
- [故障排查](user/troubleshooting.md) - 常见问题解决

### 开发者文档

- [架构概览](developer/architecture.md) - 系统设计和组件
- [API文档](developer/api.md) - Rust API参考 (rustdoc)
- [Hook内部机制](developer/hooks-internals.md) - Hook系统架构和实现
- [FFI集成指南](developer/ffi.md) - Node.js集成 (napi-rs)
- [贡献指南](developer/contributing.md) - 开发工作流和贡献指南
- [代码组织](developer/code-organization.md) - 项目结构和模块布局

### 迁移文档

- [迁移指南](migration/migration-guide.md) - 从TypeScript版本迁移
- [数据迁移过程](migration/data-migration.md) - 转换现有数据
- [回滚程序](migration/rollback.md) - 回滚到TypeScript版本
- [兼容性说明](migration/compatibility.md) - API兼容性和差异

### 专题指南

- [Context构建指南](context-building-guide.md) - 如何构建有效上下文
- [存储格式说明](storage-format.md) - .cmem文件格式规范
- [存储Traits](storage-traits.md) - 存储抽象层

## 📊 性能基准 (实测数据)

- **GitHub Repository**: [claude-mem-rust](https://github.com/anthropics/claude-mem-rust)
- **TypeScript Version**: [claude-mem](https://github.com/anthropics/claude-mem)
- **Issue Tracker**: [GitHub Issues](https://github.com/anthropics/claude-mem-rust/issues)
- **Changelog**: [CHANGELOG.md](../CHANGELOG.md)

## Performance Benchmarks

| Metric | TypeScript | Rust | Improvement |
|--------|-----------|------|-------------|
| Startup Time | ~50ms | ~5ms | **10x** ⚡ |
| Memory Usage | ~25MB | ~3MB | **8.3x** 💾 |
| Binary Size | ~15MB | ~2.8MB | **5.4x** 📦 |
| Write Speed | ~100 elem/s | ~115 elem/s | **1.15x** ⚡ |

## 🔗 快速链接

- **GitHub Repository**: [claude-mem-rust](https://github.com/your-org/claudemem-rust)
- **TypeScript Version**: [claude-mem](https://github.com/anthropics/claude-mem)
- **Issue Tracker**: [GitHub Issues](https://github.com/your-org/claudemem-rust/issues)
- **Changelog**: [CHANGELOG.md](../CHANGELOG.md)
- **安全政策**: [SECURITY.md](../SECURITY.md)

## 📚 中文文档

项目提供完整的中文文档:
- [代码分析报告](../claudedocs/CODE_ANALYSIS_CN.md)
- [进度报告](../claudedocs/PROGRESS_REPORT_CN.md)
- [MCP服务器总结](../claudedocs/MCP-SERVER-SUMMARY-CN.md)

## Getting Started

1. **Install Prerequisites**
   ```bash
   # Install Rust
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

   # Install Node.js (for FFI)
   brew install node
   ```

2. **Build the Project**
   ```bash
   cargo build --release
   ```

3. **Run Tests**
   ```bash
   cargo test --workspace
   ```

4. **Create Your First Store**
   ```bash
   cargo run -p claudemem-cli -- create my-memories.cmem
   ```

## Support

- **Documentation**: See the sections above
- **Issues**: Report bugs on [GitHub Issues](https://github.com/anthropics/claude-mem-rust/issues)
- **Discussions**: Join the [GitHub Discussions](https://github.com/anthropics/claude-mem-rust/discussions)

## License

MIT License - see [LICENSE](../LICENSE) for details.
