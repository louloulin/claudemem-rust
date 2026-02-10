# ClaudeMem Rust - 安装指南

**5分钟完成安装，3种方式可选**

---

## 目录

- [系统要求](#系统要求)
- [安装方法对比](#安装方法对比)
- [方法一：预编译二进制 (推荐)](#方法一预编译二进制-推荐)
- [方法二：从源码构建](#方法二从源码构建)
- [方法三：Cargo 安装](#方法三cargo-安装)
- [验证安装](#验证安装)
- [配置 Claude Desktop](#配置-claude-desktop)
- [故障排查](#故障排查)

---

## 系统要求

### 最低要求

| 组件 | 要求 |
|------|------|
| **操作系统** | macOS 10.15+, Ubuntu 20.04+, Windows 10+ |
| **Rust** | 1.75+ (仅构建时需要) |
| **磁盘空间** | ~50MB (二进制) + ~100MB (数据) |
| **内存** | 最低 2GB，推荐 4GB+ |

### 推荐配置

- **SSD 存储**: 显著提升 I/O 性能
- **4GB+ 内存**: 支持更大的搜索缓存
- **多核 CPU**: 加速索引构建

---

## 安装方法对比

| 方法 | 时间 | 难度 | 适用场景 | 推荐度 |
|------|------|------|----------|--------|
| **预编译二进制** | 2分钟 | ⭐ 简单 | 大多数用户 | ⭐⭐⭐⭐⭐ |
| **从源码构建** | 5-10分钟 | ⭐⭐⭐ 中等 | 开发者、定制需求 | ⭐⭐⭐⭐ |
| **Cargo 安装** | 3-5分钟 | ⭐⭐ 简单 | Rust 用户 | ⭐⭐⭐ |

---

## 方法一：预编译二进制 (推荐)

### 下载最新版本

#### macOS (Apple Silicon M1/M2/M3)

```bash
# 下载
curl -L https://github.com/yourusername/claudemem-rust/releases/latest/download/claudemem-mcp-aarch64-apple-darwin.tar.gz -o claudemem-mcp.tar.gz

# 解压
tar -xzf claudemem-mcp.tar.gz

# 安装
chmod +x claudemem-mcp
sudo mv claudemem-mcp /usr/local/bin/

# 验证
claudemem-mcp --version
# 输出: claudemem-mcp v0.1.0
```

#### macOS (Intel)

```bash
# 下载 Intel 版本
curl -L https://github.com/yourusername/claudemem-rust/releases/latest/download/claudemem-mcp-x86_64-apple-darwin.tar.gz -o claudemem-mcp.tar.gz

# 解压并安装
tar -xzf claudemem-mcp.tar.gz
chmod +x claudemem-mcp
sudo mv claudemem-mcp /usr/local/bin/

# 验证
claudemem-mcp --version
```

#### Linux (x86_64)

```bash
# 下载
curl -L https://github.com/yourusername/claudemem-rust/releases/latest/download/claudemem-mcp-x86_64-unknown-linux-gnu.tar.gz -o claudemem-mcp.tar.gz

# 解压
tar -xzf claudemem-mcp.tar.gz

# 安装
chmod +x claudemem-mcp
sudo mv claudemem-mcp /usr/local/bin/

# 验证
claudemem-mcp --version
```

#### Linux (ARM64)

```bash
# 下载 ARM64 版本
curl -L https://github.com/yourusername/claudemem-rust/releases/latest/download/claudemem-mcp-aarch64-unknown-linux-gnu.tar.gz -o claudemem-mcp.tar.gz

# 解压并安装
tar -xzf claudemem-mcp.tar.gz
chmod +x claudemem-mcp
sudo mv claudemem-mcp /usr/local/bin/
```

#### Windows (x86_64)

```powershell
# 使用 PowerShell 下载
Invoke-WebRequest -Uri "https://github.com/yourusername/claudemem-rust/releases/latest/download/claudemem-mcp-x86_64-pc-windows-msvc.zip" -OutFile "claudemem-mcp.zip"

# 解压
Expand-Archive claudemem-mcp.zip .

# 添加到 PATH (推荐使用系统设置或 PowerToys)
# 或移动到已存在的 PATH 目录
```

**Windows 安装路径建议**:
- `C:\Program Files\ClaudeMem\`
- `C:\Users\YourUsername\AppData\Local\Programs\ClaudeMem\`

---

## 方法二：从源码构建

### 前置依赖

#### macOS

```bash
# 安装 Xcode Command Line Tools
xcode-select --install

# 或安装完整 Xcode (从 App Store)
```

#### Ubuntu/Debian

```bash
# 安装构建工具
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libssl-dev

# 验证
gcc --version  # 应该 >= 9.0
```

#### Fedora/RHEL

```bash
# 安装开发工具
sudo dnf groupinstall "Development Tools"
sudo dnf install -y openssl-devel pkg-config

# 验证
gcc --version
```

#### Windows

1. 安装 [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
2. 或安装 Visual Studio Community
3. 确保勾选:
   - ✅ "Windows 10 SDK"
   - ✅ "C++ CMake tools"
   - ✅ "MSVC v143 - VS 2022 C++ x64/x86"

### 克隆并构建

```bash
# 1. 克隆仓库
git clone https://github.com/yourusername/claudemem-rust.git
cd claudemem-rust

# 2. 检查 Rust 版本
rustc --version  # 应该 >= 1.75

# 3. 构建 MCP 服务器 (推荐 --release 以获得最佳性能)
cargo build --release -p claudemem-mcp

# 预计时间: 5-10分钟 (取决于 CPU)

# 4. 验证构建
./target/release/claudemem-mcp --version
```

### 可选：构建其他组件

```bash
# 构建守护进程
cargo build --release -p claudemem-daemon

# 构建 CLI 工具
cargo build --release -p claudemem-cli

# 构建插件
cargo build --release -p claudemem-plugin

# 构建所有组件
cargo build --workspace --release
```

### 安装到系统

```bash
# macOS/Linux
sudo cp target/release/claudemem-mcp /usr/local/bin/
sudo cp target/release/claudemem-daemon /usr/local/bin/
sudo cp target/release/claudemem-cli /usr/local/bin/

# Windows
copy target\release\claudemem-mcp.exe C:\Program Files\ClaudeMem\
```

---

## 方法三：Cargo 安装

### 安装 Rust 工具链

如果尚未安装 Rust：

```bash
# 使用 rustup 安装
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 配置当前 shell
source $HOME/.cargo/env

# 验证
rustc --version
cargo --version
```

### 安装 ClaudeMem

```bash
# 从 crates.io 安装 (可用时)
cargo install claudemem-mcp

# 或从本地源码安装
cargo install --path . -p claudemem-mcp

# 验证
claudemem-mcp --version
```

### Cargo 安装的优势

- ✅ 自动处理依赖
- ✅ 二进制文件自动添加到 `~/.cargo/bin`
- ✅ 便于版本管理和更新 (`cargo install --force`)

---

## 验证安装

### 测试 MCP 服务器

```bash
# 检查版本
claudemem-mcp --version
# 预期输出: claudemem-mcp v0.1.0

# 查看帮助信息
claudemem-mcp --help
```

### 测试守护进程 (可选)

```bash
# 启动守护进程
claudemem-daemon start

# 检查状态
claudemem-daemon status
# 预期输出: ● claudemem-daemon is running (PID: xxxxx)

# 测试 HTTP API
curl http://localhost:37777/health
# 预期输出: {"status":"ok","version":"0.1.0"}

# 停止守护进程
claudemem-daemon stop
```

### 测试 CLI 工具

```bash
# 创建测试存储
claudemem-cli create test.cmem

# 添加观察记录
claudemem-cli put test.cmem --type decision --content "测试安装"

# 搜索
claudemem-cli search test.cmem "测试"

# 清理
rm test.cmem
```

---

## 配置 Claude Desktop

### 步骤 1: 找到配置文件

Claude Desktop 配置文件位置：

| 操作系统 | 路径 |
|----------|------|
| **macOS** | `~/Library/Application Support/Claude/claude_desktop_config.json` |
| **Windows** | `%APPDATA%\Claude\claude_desktop_config.json` |
| **Linux** | `~/.config/Claude/claude_desktop_config.json` |

### 步骤 2: 编辑配置文件

打开配置文件并添加以下内容：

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
        "RUST_LOG": "info",
        "CLAUDEMEM_STORE_PATH": "~/.claudemem/store.cmem"
      }
    }
  }
}
```

#### 路径示例

**macOS (预编译二进制)**:
```json
"command": "/usr/local/bin/claudemem-mcp"
```

**macOS (从源码构建)**:
```json
"command": "/Users/username/claudemem-rust/target/release/claudemem-mcp"
```

**Linux**:
```json
"command": "/home/username/claudemem-rust/target/release/claudemem-mcp"
```

**Windows** (注意双反斜杠):
```json
"command": "C:\\Users\\username\\claudemem-rust\\target\\release\\claudemem-mcp.exe"
```

或使用正斜杠 (Windows 也支持):
```json
"command": "C:/Users/username/claudemem-rust/target/release/claudemem-mcp.exe"
```

### 步骤 3: 使用守护进程 (可选但推荐)

如果使用守护进程获得更好性能：

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/usr/local/bin/claudemem-mcp",
      "args": [
        "--daemon-url", "http://localhost:37777",
        "--server-name", "claudemem-mcp"
      ],
      "env": {
        "RUST_LOG": "info"
      }
    }
  }
}
```

**然后启动守护进程**:
```bash
claudemem-daemon start --port 37777
```

### 步骤 4: 重启 Claude Desktop

**完全退出** Claude Desktop 并重新启动：

- **macOS**: Cmd+Q → 从应用程序重新打开
- **Windows**: 从系统托盘完全退出 → 重新打开
- **Linux**: Alt+F4 → 重新打开

---

## 验证 Claude Desktop 集成

### 测试 1: 检查工具可用性

在 Claude Code 中输入：

```
你: 你能访问claudemem工具吗？
```

**预期响应**:
```
Claude: 可以！我可以访问claudemem MCP服务器，提供以下工具：
- __IMPORTANT: 查看系统重要信息
- search: 搜索记忆 (混合搜索: 关键词+语义+时间)
- timeline: 查看时间线
- get_observations: 获取观察记录详情
```

### 测试 2: 存储第一条记忆

```
你: 记住：我今天安装了ClaudeMem Rust版本
```

**预期响应**:
```
Claude: ✅ 已存储记忆: "我今天安装了ClaudeMem Rust版本"
```

### 测试 3: 搜索记忆

```
你: 我今天做了什么？
```

**预期响应**:
```
Claude: 根据记忆，你今天安装了ClaudeMem Rust版本。
```

---

## 故障排查

### 问题 1: "command not found"

**症状**: 执行 `claudemem-mcp` 提示命令未找到

**原因**: 二进制文件不在 PATH 中

**解决方案**:

```bash
# 检查文件是否存在
which claudemem-mcp

# 如果未找到，添加到 PATH (临时)
export PATH="/usr/local/bin:$PATH"

# 永久添加 (添加到 ~/.bashrc 或 ~/.zshrc)
echo 'export PATH="/usr/local/bin:$PATH"' >> ~/.zshrc
source ~/.zshrc

# 或使用绝对路径
/usr/local/bin/claudemem-mcp --version
```

### 问题 2: "Permission denied"

**症状**: 执行二进制文件时提示权限拒绝

**解决方案**:

```bash
# 添加执行权限
chmod +x /usr/local/bin/claudemem-mcp

# 或使用 sudo 运行
sudo /usr/local/bin/claudemem-mcp --version
```

### 问题 3: Claude Desktop 看不到工具

**症状**: 重启后 Claude Code 中没有 claudemem 工具

**诊断步骤**:

```bash
# 1. 验证配置文件路径
cat ~/Library/Application\ Support/Claude/claude_desktop_config.json

# 2. 验证二进制文件存在且可执行
ls -l /usr/local/bin/claudemem-mcp

# 3. 手动测试 MCP 服务器
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' | claudemem-mcp

# 4. 查看 Claude Desktop 日志
# macOS: ~/Library/Logs/Claude/
tail -f ~/Library/Logs/Claude/*.log
```

**常见原因**:

| 问题 | 解决方案 |
|------|----------|
| 路径使用相对路径 | 使用绝对路径 |
| Windows 反斜杠未转义 | 使用双反斜杠或正斜杠 |
| JSON 格式错误 | 验证 JSON 有效性 |
| 二进制文件无执行权限 | `chmod +x` |

### 问题 4: 构建失败

#### 错误: "linker `cc` not found"

**macOS**:
```bash
xcode-select --install
```

**Ubuntu/Debian**:
```bash
sudo apt-get install build-essential
```

**Windows**: 安装 [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)

#### 错误: "openssl/ssl.h file not found"

**macOS**:
```bash
brew install openssl
export OPENSSL_DIR=/usr/local/opt/openssl
```

**Ubuntu/Debian**:
```bash
sudo apt-get install libssl-dev pkg-config
```

**Windows**:
```bash
vcpkg install openssl:x64-windows
```

#### 错误: "Out of memory"

**解决方案**:
```bash
# 限制并行编译数
export CARGO_BUILD_JOBS=2
cargo build --release -p claudemem-mcp
```

### 问题 5: 守护进程无法启动

#### 症状: "Address already in use"

```bash
# 检查端口占用
lsof -i :37777

# 停止占用进程或使用其他端口
claudemem-daemon start --port 37778
```

#### 症状: "PID file exists"

```bash
# 清理 PID 文件
rm ~/.claudemem/daemon.pid

# 重启守护进程
claudemem-daemon start
```

---

## 卸载

### 完全卸载 ClaudeMem

```bash
# 1. 停止守护进程
claudemem-daemon stop

# 2. 删除二进制文件
sudo rm /usr/local/bin/claudemem-mcp
sudo rm /usr/local/bin/claudemem-daemon
sudo rm /usr/local/bin/claudemem-cli

# 3. 删除数据 (可选，警告: 会丢失所有记忆)
rm -rf ~/.claudemem

# 4. 从 Claude Desktop 配置中删除
# 编辑 claude_desktop_config.json，删除 "claudemem" 条目
```

### 保留数据的卸载

```bash
# 仅删除二进制文件，保留数据
sudo rm /usr/local/bin/claudemem-mcp

# 备份数据
cp -r ~/.claudemem ~/claudemem-backup
```

---

## 下一步

安装完成后，请查看：

- **[使用指南](03-usage.md)** - 学习如何使用 CLI 和守护进程
- **[Claude Code 集成](04-claude-code-integration.md)** - 深入了解 MCP 集成
- **[故障排查](07-troubleshooting.md)** - 解决常见问题

---

**最后更新**: 2026年2月10日
**版本**: v0.1.0-beta
