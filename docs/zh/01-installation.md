# ClaudeMem MCP 插件 - 安装指南

在 5 分钟内快速上手 ClaudeMem MCP 插件，配合 Claude Code 使用。

## 前置检查

在安装之前，请确保您具备以下条件：

- **Claude Desktop** 已安装（支持 MCP 的最新版本）
- **Rust 工具链**（1.70+）- 仅在从源码构建时需要
- **约 50MB** 可用磁盘空间

### 验证 Claude Desktop 安装

```bash
# macOS
ls ~/Library/Application\ Support/Claude/claude_desktop_config.json

# Windows
dir %APPDATA%\Claude\claude_desktop_config.json

# Linux
ls ~/.config/Claude/claude_desktop_config.json
```

如果文件存在，说明您已准备好继续！

---

## 安装方法

选择适合您的安装方式：

| 方法 | 所需时间 | 难度 | 适合人群 |
|--------|---------------|------------|----------|
| **预编译二进制** | 2 分钟 | 简单 | 大多数用户 |
| **Cargo 构建** | 5-10 分钟 | 中等 | 开发者 |

---

## 方法一：预编译二进制（推荐）

### 下载最新版本

1. **访问发布页面**：https://github.com/yourusername/claudemem-rust/releases

2. **下载适合您平台的二进制文件**：

   ```bash
   # macOS (Apple Silicon M1/M2/M3)
   curl -L https://github.com/yourusername/claudemem-rust/releases/latest/download/claudemem-mcp-aarch64-apple-darwin.tar.gz -o claudemem-mcp.tar.gz

   # macOS (Intel)
   curl -L https://github.com/yourusername/claudemem-rust/releases/latest/download/claudemem-mcp-x86_64-apple-darwin.tar.gz -o claudemem-mcp.tar.gz

   # Linux (x86_64)
   curl -L https://github.com/yourusername/claudemem-rust/releases/latest/download/claudemem-mcp-x86_64-unknown-linux-gnu.tar.gz -o claudemem-mcp.tar.gz

   # Windows (x86_64)
   curl -L https://github.com/yourusername/claudemem-rust/releases/latest/download/claudemem-mcp-x86_64-pc-windows-msvc.zip -o claudemem-mcp.zip
   ```

3. **解压并安装**：

   ```bash
   # macOS & Linux
   tar -xzf claudemem-mcp.tar.gz
   chmod +x claudemem-mcp
   sudo mv claudemem-mcp /usr/local/bin/

   # Windows (PowerShell)
   Expand-Archive claudemem-mcp.zip .
   # 将文件移动到 PATH 中的目录
   ```

4. **验证安装**：

   ```bash
   claudemem-mcp --version
   # 输出: claudemem-mcp v0.1.0
   ```

---

## 方法二：从源码构建

### 步骤 1：克隆仓库

```bash
git clone https://github.com/yourusername/claudemem-rust.git
cd claudemem-rust
```

### 步骤 2：构建 MCP 服务器

```bash
cargo build --release -p claudemem-mcp
```

构建过程需要 5-10 分钟，具体时间取决于您的系统配置。

### 步骤 3：验证构建

```bash
./target/release/claudemem-mcp --version
# 输出: claudemem-mcp v0.1.0
```

---

## 配置 Claude Desktop

### 步骤 1：定位配置文件

找到您的 Claude Desktop 配置文件：

- **macOS**: `~/Library/Application Support/Claude/claude_desktop_config.json`
- **Windows**: `%APPDATA%\Claude\claude_desktop_config.json`
- **Linux**: `~/.config/Claude/claude_desktop_config.json`

### 步骤 2：添加 ClaudeMem 配置

在文本编辑器中打开配置文件，添加以下内容：

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/usr/local/bin/claudemem-mcp",
      "args": [
        "--store-path", "~/.claudemem/store.cmem",
        "--server-name", "claudemem"
      ],
      "env": {
        "RUST_LOG": "info"
      }
    }
  }
}
```

**重要提示**：根据您的安装方式调整 `command` 路径：

```json
"command": "/usr/local/bin/claudemem-mcp"           // macOS/Linux (二进制安装)
"command": "/home/user/claudemem-rust/target/release/claudemem-mcp"  // Linux (源码构建)
"command": "C:\\claudemem-rust\\target\\release\\claudemem-mcp.exe"  // Windows
```

### 步骤 3：重启 Claude Desktop

**完全退出并重启** Claude Desktop：

- **macOS**: Cmd+Q，然后从应用程序重新打开
- **Windows**: 从系统托盘关闭，然后重新打开
- **Linux**: Alt+F4，然后重新打开

---

## 验证安装

### 测试 1：检查 MCP 服务器连接

在 Claude Code 中输入：

```
您: 列出可用的 MCP 工具
```

**预期响应**：

```
Claude: 可以！我已连接到 claudemem MCP 服务器，可以使用以下工具：
  - __IMPORTANT: 查看 3 层模式文档
  - search: 搜索记忆
  - timeline: 查看按时间顺序的记忆时间线
  - get_observations: 获取观察记录
```

### 测试 2：存储您的第一条记忆

```
您: 记住：我今天正在安装 ClaudeMem MCP 插件
Claude: ✅ 已存储记忆："我今天正在安装 ClaudeMem MCP 插件"
```

### 测试 3：搜索您的记忆

```
您: 我刚才让你记住的是什么？
Claude: 您让我记住："我今天正在安装 ClaudeMem MCP 插件"
```

---

## 平台特定说明

### macOS

1. **权限问题**：如果运行二进制文件时出现"permission denied"错误：

   ```bash
   sudo chown root:wheel /usr/local/bin/claudemem-mcp
   sudo chmod 4755 /usr/local/bin/claudemem-mcp
   ```

2. **Apple Silicon**：确保为 M1/M2/M3 Mac 下载 `aarch64-apple-darwin` 二进制文件。

### Linux

1. **依赖项**：确保您已安装以下系统库：

   ```bash
   # Ubuntu/Debian
   sudo apt-get install -y build-essential pkg-config libssl-dev

   # Fedora/RHEL
   sudo dnf install -y gcc make pkg-config openssl-devel
   ```

2. **文件权限**：

   ```bash
   chmod +x claudemem-mcp
   ```

### Windows

1. **路径分隔符**：在配置文件路径中使用双反斜杠：

   ```json
   "command": "C:\\Users\\YourUsername\\claudemem-rust\\target\\release\\claudemem-mcp.exe"
   ```

2. **PowerShell 执行策略**：如果运行脚本时遇到问题：

   ```powershell
   Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser
   ```

---

## 故障排查

### 问题："ClaudeMem 工具未出现"

**原因**：Claude Desktop 无法找到 MCP 服务器二进制文件。

**解决方案**：

1. 检查配置中的文件路径是否正确
2. 验证二进制文件存在且可执行：

   ```bash
   ls -l /usr/local/bin/claudemem-mcp  # 应显示 -rwxr-xr-x
   ```

3. 检查 Claude Desktop 日志：

   - macOS: `~/Library/Logs/Claude/`
   - Windows: `%APPDATA%\Claude\logs\`
   - Linux: `~/.config/Claude/logs/`

### 问题："Permission denied" 错误

**解决方案**：

```bash
chmod +x /usr/local/bin/claudemem-mcp
```

### 问题："Command not found"

**原因**：二进制文件不在您的 PATH 中。

**解决方案**：

```bash
# 检查二进制文件是否存在
which claudemem-mcp

# 如果未找到，添加到 PATH（添加到 ~/.bashrc 或 ~/.zshrc）
export PATH="/usr/local/bin:$PATH"

# 或在配置中使用完整路径
"command": "/full/path/to/claudemem-mcp"
```

### 问题："Claude Desktop 启动时崩溃"

**原因**：配置文件中的 JSON 格式无效。

**解决方案**：

1. 验证您的 JSON：

   ```bash
   cat ~/Library/Application\ Support/Claude/claude_desktop_config.json | python3 -m json.tool
   ```

2. 检查是否有尾随逗号或缺失的引号

3. 使用 JSON 验证工具：https://jsonlint.com/

---

## 下一步

现在您已安装 ClaudeMem：

1. **阅读 [集成指南](../CLAUDE_CODE_INTEGRATION.md)** 了解详细使用示例
2. **查看 [故障排查](../TROUBLESHOOTING.md)** 解决常见问题
3. **探索 [API 参考](../mcp-api-reference.md)** 了解高级功能

### 快速使用示例

```
# 存储记忆
您: 记住：相比 C++，我更喜欢 Rust 进行系统编程

# 搜索记忆
您: 我对编程语言有什么看法？

# 查看时间线
您: 按时间顺序显示我最近的记忆

# 使用提示模板
您: 使用 summarize 模板压缩我的最近 5 条记忆
```

---

## 高级配置

### 环境变量

在配置中使用环境变量自定义行为：

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/usr/local/bin/claudemem-mcp",
      "args": ["--store-path", "~/.claudemem/store.cmem"],
      "env": {
        "RUST_LOG": "debug",              // 启用调试日志
        "CLAUDEMEM_STORE_PATH": "/custom/path/store.cmem",  // 自定义存储位置
        "CLAUDEMEM_MAX_RESULTS": "50"     // 最大搜索结果数
      }
    }
  }
}
```

### 使用守护进程（可选）

为获得更好的性能，可以将 ClaudeMem 作为后台守护进程运行：

```bash
# 启动守护进程
claudemem-daemon start --port 37777

# 更新配置以使用守护进程
{
  "mcpServers": {
    "claudemem": {
      "command": "/usr/local/bin/claudemem-mcp",
      "args": ["--daemon-url", "http://localhost:37777"]
    }
  }
}
```

详情请参阅 [守护进程设置指南](../../claudemem-daemon/DAEMON_SETUP.md)。

---

## 卸载

要卸载 ClaudeMem：

```bash
# 删除二进制文件
sudo rm /usr/local/bin/claudemem-mcp

# 删除数据（可选）
rm -rf ~/.claudemem

# 从 Claude Desktop 配置中删除
# 编辑 claude_desktop_config.json 并从 "mcpServers" 中删除 "claudemem" 条目
```

---

## 获取帮助

- **GitHub Issues**: https://github.com/yourusername/claudemem-rust/issues
- **文档**: https://github.com/yourusername/claudemem-rust/blob/main/docs/README.md
- **MCP 协议**: https://modelcontextprotocol.io/

---

**最后更新**: 2026-02-09
**版本**: 0.1.0
