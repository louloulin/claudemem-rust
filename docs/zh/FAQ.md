# ClaudeMem 常见问题解答 (FAQ)

**最后更新**: 2026-02-10
**版本**: v1.0

---

## 快速导航

- [安装问题](#安装问题)
- [配置问题](#配置问题)
- [使用问题](#使用问题)
- [性能问题](#性能问题)
- [故障排查](#故障排查)
- [高级问题](#高级问题)

---

## 安装问题

### Q1: 如何快速安装 ClaudeMem？

**A**: 推荐使用 `/plugin` 命令（最简单）：

```bash
# 在 Claude Code 中运行
/plugin install https://github.com/yourusername/claudemem-rust
```

或者下载预编译二进制（2 分钟）：

```bash
# macOS
curl -L https://github.com/yourusername/claudemem-rust/releases/latest/download/claudemem-mcp-aarch64-apple-darwin.tar.gz | tar xz
sudo mv claudemem-mcp /usr/local/bin/
```

📖 **详细指南**: [安装指南](./02-installation.md)

---

### Q2: 支持哪些操作系统？

**A**: 完整支持三大平台：
- ✅ **macOS** (Intel 和 Apple Silicon)
- ✅ **Linux** (x86_64)
- ✅ **Windows** (x86_64)

---

### Q3: 安装后验证失败怎么办？

**A**: 按以下步骤检查：

1. **验证二进制文件**：

```bash
claudemem-mcp --version
# 应该显示: claudemem-mcp v0.1.0
```

2. **测试服务器启动**：

```bash
claudemem-mcp --store /tmp/test.cmem --port 37778
# 应该显示: Listening on http://127.0.0.1:37778
```

3. **检查端口占用**：

```bash
# macOS/Linux
lsof -i :37778

# Windows
netstat -ano | findstr :37778
```

如果端口被占用，更换端口：

```bash
claudemem-mcp --store ~/.claude-mem/store.cmem --port 9999
```

---

### Q4: Rust 编译太慢怎么办？

**A**: 使用预编译二进制（推荐）或使用 cargo 的并行编译：

```bash
# 使用更多并行任务
export CARGO_BUILD_JOBS=8
cargo build --release -p claudemem-mcp
```

---

### Q5: 如何卸载 ClaudeMem？

**A**:

如果使用 `/plugin` 安装：

```bash
/plugin uninstall claudemem-rust
```

如果手动安装：

```bash
# 1. 停止服务器
pkill claudemem-mcp

# 2. 删除二进制
sudo rm /usr/local/bin/claudemem-mcp

# 3. 删除配置（编辑配置文件，移除 claudemem 部分）

# 4. （可选）删除数据
rm -rf ~/.claude-mem
```

---

## 配置问题

### Q6: 如何配置 Claude Desktop？

**A**: 编辑配置文件：

**macOS**: `~/Library/Application Support/Claude/claude_desktop_config.json`

**Linux**: `~/.config/Claude/claude_desktop_config.json`

**Windows**: `%APPDATA%\Claude\claude_desktop_config.json`

添加以下内容：

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "http",
      "args": ["127.0.0.1", "37778"]
    }
  }
}
```

然后重启 Claude Desktop。

---

### Q7: 如何更改存储文件位置？

**A**: 使用 `--store` 参数或环境变量：

```bash
# 方式 1: 命令行参数
claudemem-mcp --store /custom/path/store.cmem

# 方式 2: 环境变量
export CLAUDEMEM_STORE=/custom/path/store.cmem
claudemem-mcp
```

---

### Q8: 如何更改服务器端口？

**A**:

```bash
# 方式 1: 命令行参数
claudemem-mcp --port 9999

# 方式 2: 环境变量
export CLAUDEMEM_PORT=9999
claudemem-mcp
```

记得同步更新 Claude Desktop 配置中的端口。

---

### Q9: 如何让服务器开机自动启动？

**A**:

**macOS** - 使用 launchd:

```bash
# 创建 plist 文件
launchctl load ~/Library/LaunchAgents/com.claudemem.server.plist
```

**Linux** - 使用 systemd:

```bash
sudo systemctl enable claudemem
sudo systemctl start claudemem
```

📖 **详细指南**: [Claude Code 集成指南](./06-claude-code-plugin-integration.md)

---

### Q10: 配置文件格式错误怎么办？

**A**: 常见错误和解决方法：

1. **缺少逗号**：

```json
// ❌ 错误
{
  "mcpServers": {
    "claudemem": {
      "command": "http"
    }  // ← 缺少逗号
    "other": { ... }
  }
}

// ✅ 正确
{
  "mcpServers": {
    "claudemem": {
      "command": "http"
    },  // ← 添加逗号
    "other": { ... }
  }
}
```

2. **使用 JSON 验证器**：

```bash
# 验证 JSON 格式
cat claude_desktop_config.json | jq .
```

---

## 使用问题

### Q11: 如何开始使用 ClaudeMem？

**A**: 安装完成后，在 Claude Code 对话中：

```
你: 请记住我的项目使用 Rust 开发

Claude: ✅ 已记录到记忆中
```

之后可以搜索：

```
你: 我用什么语言开发项目？

Claude: 根据记忆，你的项目使用 Rust 开发。
```

---

### Q12: ClaudeMem 记住哪些内容？

**A**: ClaudeMem 会记录：
- ✅ 会话中的重要信息（通过 `__IMPORTANT` 工具）
- ✅ 你明确要求记住的内容
- ✅ 会话总结（自动生成）
- ✅ 工具调用记录

**不会记录**：
- ❌ 敏感信息（密码、密钥等）
- ❌ 临时对话
- ❌ 你明确要求不记录的内容

---

### Q13: 如何搜索记忆？

**A**: 在 Claude Code 对话中直接提问：

```
你: 搜索关于 Rust 开发的所有信息

你: 显示最近一周的记忆

你: 我之前问过关于配置的问题吗？
```

ClaudeMem 会自动使用混合搜索（关键词 + 语义 + 时间）。

---

### Q14: 如何查看所有记忆？

**A**:

```bash
# 使用 CLI
claudemem-mcp query --store ~/.claude-mem/store.cmem

# 查看时间线
claudemem-mcp timeline --store ~/.claude-mem/store.cmem
```

📖 **详细指南**: [使用指南](./03-usage.md)

---

### Q15: 如何删除特定记忆？

**A**: 当前版本不支持直接删除。建议：
1. 使用搜索功能定位相关记忆
2. 在新对话中更新或更正信息
3. 未来版本会添加删除功能

---

### Q16: 如何导出记忆数据？

**A**:

```bash
# 备份存储文件
cp ~/.claude-mem/store.cmem ~/.claude-mem/store.cmem.backup

# 导出为 JSON（需要使用 CLI 工具）
claudemem-mcp export --store ~/.claude-mem/store.cmem --format json > memories.json
```

---

### Q17: 多个 Claude Code 窗口可以共享记忆吗？

**A**: 可以！所有窗口连接到同一个 MCP 服务器，共享同一个存储文件。

---

### Q18: 如何在不同机器间同步记忆？

**A**: 当前版本不支持自动同步。手动方法：

1. **导出数据**：

```bash
# 机器 A
cp ~/.claude-mem/store.cmem /backup/
```

2. **传输到另一台机器**（使用 scp、云存储等）

3. **导入数据**：

```bash
# 机器 B
cp /backup/store.cmem ~/.claude-mem/store.cmem
```

---

## 性能问题

### Q19: ClaudeMem 比 TypeScript 版本快多少？

**A**:

| 指标 | TypeScript | Rust | 提升 |
|------|-----------|------|------|
| 启动时间 | ~500ms | ~50ms | **10x** |
| 内存占用 | ~200MB | ~25MB | **8x** |
| 二进制大小 | ~50MB | ~3MB | **94%** |

---

### Q20: 搜索速度慢怎么办？

**A**: 优化建议：

1. **检查存储文件大小**：

```bash
du -sh ~/.claude-mem/store.cmem
```

2. **如果文件很大（>100MB），考虑归档**：

```bash
# 创建新的存储文件
claudemem-mcp --store ~/.claude-mem/store-new.cmem
```

3. **使用更具体的关键词**搜索

---

### Q21: 服务器占用多少内存？

**A**: 典型内存占用：
- **空闲时**: ~20MB
- **轻量使用**: ~25MB
- **大量记忆**: ~50MB

相比 TypeScript 版本节省约 175MB。

---

### Q22: 如何提高搜索精度？

**A**: 提示：
1. 使用具体的关键词而非模糊描述
2. 结合时间范围："上周的配置问题"
3. 使用多个关键词："Rust 配置 端口"
4. 优先使用 `__IMPORTANT` 工具标记重要信息

---

## 故障排查

### Q23: Claude Code 中看不到 ClaudeMem 工具

**A**: 检查清单：

1. ✅ **服务器是否运行**：

```bash
curl http://127.0.0.1:37778/health
```

2. ✅ **配置文件是否正确**：

```bash
cat ~/Library/Application\ Support/Claude/claude_desktop_config.json | jq .
```

3. ✅ **是否重启了 Claude Desktop**

4. ✅ **端口是否正确**（配置文件和服务器端口必须一致）

---

### Q24: 连接错误 "ECONNREFUSED"

**A**: 原因和解决：

**原因 1**: 服务器未启动

```bash
# 解决：启动服务器
claudemem-mcp --store ~/.claude-mem/store.cmem
```

**原因 2**: 端口错误

```bash
# 解决：检查端口
lsof -i :37778
```

**原因 3**: 防火墙阻止

```bash
# macOS
sudo /usr/libexec/ApplicationFirewall/socketfilterfw --add /usr/local/bin/claudemem-mcp

# Linux
sudo ufw allow 37778
```

---

### Q25: 数据损坏怎么办？

**A**: WAL (Write-Ahead Log) 会自动恢复：

1. **检查 WAL 文件**：

```bash
ls -la ~/.claude-mem/store.cmem.wal
```

2. **重启服务器**（会自动恢复）：

```bash
claudemem-mcp --store ~/.claude-mem/store.cmem
```

3. **如果恢复失败**，从备份恢复：

```bash
cp ~/.claude-mem/store.cmem.backup ~/.claude-mem/store.cmem
```

---

### Q26: 如何启用调试日志？

**A**:

```bash
# 启用调试模式
RUST_LOG=debug claudemem-mcp --store ~/.claude-mem/store.cmem

# 只显示错误
RUST_LOG=error claudemem-mcp --store ~/.claude-mem/store.cmem

# 详细日志
RUST_LOG=trace claudemem-mcp --store ~/.claude-mem/store.cmem
```

---

### Q27: 内存泄漏怎么办？

**A**: 检查和解决：

1. **检查内存占用**：

```bash
# macOS/Linux
ps aux | grep claudemem-mcp

# 查看详细信息
top -p $(pgrep claudemem-mcp)
```

2. **重启服务器**：

```bash
pkill claudemem-mcp
claudemem-mcp --store ~/.claude-mem/store.cmem
```

3. **如果问题持续**，提交 Issue 并附带日志。

---

## 高级问题

### Q28: 如何从 TypeScript 版本迁移？

**A**:

1. **导出 TypeScript 版本数据**：

```bash
# TypeScript claude-mem
cat ~/.claude-mem/memories.json
```

2. **转换格式**（需要转换脚本，未来会提供）

3. **导入到 Rust 版本**：

```bash
claudemem-mcp import --source memories.json --store ~/.claude-mem/store.cmem
```

📖 **详细迁移指南**（计划中）

---

### Q29: 如何自定义记忆保留策略？

**A**: 当前版本不支持自动清理。手动方法：

1. 定期归档旧数据
2. 创建新的存储文件
3. 使用备份/恢复策略

未来版本会添加：
- 自动过期策略
- 记忆重要性评分
- 自动归档功能

---

### Q30: 如何开发自定义插件？

**A**: ClaudeMem 支持插件系统：

📖 **详细指南**: [插件系统](./07-plugin-system.md)

基本步骤：
1. 了解 Hook 系统
2. 实现 Hook 回调
3. 在 `plugin.json` 中声明
4. 测试和部署

---

### Q31: 如何监控服务器状态？

**A**:

```bash
# 健康检查
curl http://127.0.0.1:37778/health

# 统计信息
curl http://127.0.0.1:37778/stats

# 日志监控
tail -f /var/log/claudemem.log
```

---

### Q32: 如何限制资源使用？

**A**: 使用系统工具：

```bash
# 限制内存（Linux）
ulimit -v 524288  # 512MB

# 限制 CPU（macOS）
cpulimit -l 50 -p $(pgrep claudemem-mcp)

# 使用 cgroup（Linux）
cgcreate -g memory:/claudemem
echo 524288000 > /sys/fs/cgroup/memory/claudemem/memory.limit_in_bytes
```

---

## 其他问题

### Q33: ClaudeMem 是开源的吗？

**A**: 是的！
- **许可证**: AGPL-3.0
- **仓库**: https://github.com/yourusername/claudemem-rust
- **贡献**: 欢迎提交 Pull Request

---

### Q34: 如何报告 Bug？

**A**:

1. **搜索现有 Issues**：确认问题未被报告
2. **创建新 Issue**，包含：
   - ClaudeMem 版本
   - 操作系统
   - 重现步骤
   - 日志（`RUST_LOG=debug`）
   - 预期行为 vs 实际行为

🔗 [提交 Issue](https://github.com/yourusername/claudemem-rust/issues)

---

### Q35: 如何贡献代码？

**A**:

📖 **详细指南**: [开发指南](./11-development.md)

基本流程：
1. Fork 仓库
2. 创建特性分支
3. 编写代码和测试
4. 提交 Pull Request
5. 等待代码审查

---

### Q36: ClaudeMem 会收集数据吗？

**A**: 不会！ClaudeMem：
- ❌ 不收集任何用户数据
- ❌ 不联网（除了本地 MCP 连接）
- ❌ 不发送任何信息到外部服务器
- ✅ 所有数据存储在本地

---

### Q37: 与其他记忆插件相比有什么优势？

**A**:

| 特性 | ClaudeMem | 其他 |
|------|-----------|------|
| 性能 | 10x 更快 | - |
| 内存占用 | 8x 更少 | - |
| 混合搜索 | ✅ | 部分 |
| 崩溃安全 | ✅ WAL | 部分 |
| 类型安全 | ✅ Rust | - |
| 跨平台 | ✅ 全平台 | 部分 |

---

### Q38: 未来路线图是什么？

**A**:

**v0.2.0** (计划中):
- [ ] 记忆删除功能
- [ ] 自动归档
- [ ] 云端同步
- [ ] Web UI

**v0.3.0** (计划中):
- [ ] 多模型支持
- [ ] 高级分析
- [ ] 团队协作

📖 **完整路线图**: [项目文档](./01-introduction.md)

---

## 仍有问题？

1. 📖 查看 [完整文档](./README.md)
2. 🔍 [搜索现有 Issues](https://github.com/yourusername/claudemem-rust/issues)
3. 💬 加入社区讨论
4. 📧 创建新 Issue

---

**文档版本**: v1.0
**最后更新**: 2026-02-10
**反馈**: 如果这个 FAQ 帮到了你，或者你有新的问题，请告诉我们！
