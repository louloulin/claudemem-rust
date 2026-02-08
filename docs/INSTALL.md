# ClaudeMem MCP Plugin - Installation Guide

Get up and running with ClaudeMem MCP plugin for Claude Code in 5 minutes.

## Prerequisites Check

Before installing, ensure you have:

- **Claude Desktop** installed (latest version with MCP support)
- **Rust toolchain** (1.70+) - only if building from source
- **~50MB** free disk space

### Verify Claude Desktop Installation

```bash
# macOS
ls ~/Library/Application\ Support/Claude/claude_desktop_config.json

# Windows
dir %APPDATA%\Claude\claude_desktop_config.json

# Linux
ls ~/.config/Claude/claude_desktop_config.json
```

If the file exists, you're ready to proceed!

---

## Installation Methods

Choose the method that suits you:

| Method | Time Required | Difficulty | Best For |
|--------|---------------|------------|----------|
| **Pre-built Binary** | 2 min | Easy | Most users |
| **Cargo Build** | 5-10 min | Medium | Developers |

---

## Method 1: Pre-built Binary (Recommended)

### Download the Latest Release

1. **Visit the releases page**: https://github.com/yourusername/claudemem-rust/releases

2. **Download the appropriate binary for your platform**:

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

3. **Extract and install**:

   ```bash
   # macOS & Linux
   tar -xzf claudemem-mcp.tar.gz
   chmod +x claudemem-mcp
   sudo mv claudemem-mcp /usr/local/bin/

   # Windows (PowerShell)
   Expand-Archive claudemem-mcp.zip .
   # Move to a directory in your PATH
   ```

4. **Verify installation**:

   ```bash
   claudemem-mcp --version
   # Output: claudemem-mcp v0.1.0
   ```

---

## Method 2: Build from Source

### Step 1: Clone the Repository

```bash
git clone https://github.com/yourusername/claudemem-rust.git
cd claudemem-rust
```

### Step 2: Build the MCP Server

```bash
cargo build --release -p claudemem-mcp
```

This will take 5-10 minutes depending on your system.

### Step 3: Verify the Build

```bash
./target/release/claudemem-mcp --version
# Output: claudemem-mcp v0.1.0
```

---

## Configure Claude Desktop

### Step 1: Locate Your Config File

Find your Claude Desktop configuration file:

- **macOS**: `~/Library/Application Support/Claude/claude_desktop_config.json`
- **Windows**: `%APPDATA%\Claude\claude_desktop_config.json`
- **Linux**: `~/.config/Claude/claude_desktop_config.json`

### Step 2: Add ClaudeMem Configuration

Open the config file in a text editor and add the following:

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

**Important**: Adjust the `command` path based on your installation:

```json
"command": "/usr/local/bin/claudemem-mcp"           // macOS/Linux (binary install)
"command": "/home/user/claudemem-rust/target/release/claudemem-mcp"  // Linux (source build)
"command": "C:\\claudemem-rust\\target\\release\\claudemem-mcp.exe"  // Windows
```

### Step 3: Restart Claude Desktop

**Completely quit and restart** Claude Desktop:

- **macOS**: Cmd+Q, then reopen from Applications
- **Windows**: Close from tray, then reopen
- **Linux**: Alt+F4, then reopen

---

## Verify Installation

### Test 1: Check MCP Server Connection

In Claude Code, type:

```
You: Can you list available MCP tools?
```

**Expected response**:

```
Claude: Yes! I have access to the claudemem MCP server with these tools:
  - __IMPORTANT: View 3-Layer Pattern documentation
  - search: Search through memories
  - timeline: View chronological memory timeline
  - get_observations: Get observation records
```

### Test 2: Store Your First Memory

```
You: Remember: I'm installing ClaudeMem MCP plugin today
Claude: ✅ Stored memory: "I'm installing ClaudeMem MCP plugin today"
```

### Test 3: Search Your Memory

```
You: What did I just tell you to remember?
Claude: You told me to remember: "I'm installing ClaudeMem MCP plugin today"
```

---

## Platform-Specific Notes

### macOS

1. **Permission Issues**: If you get "permission denied" when running the binary:

   ```bash
   sudo chown root:wheel /usr/local/bin/claudemem-mcp
   sudo chmod 4755 /usr/local/bin/claudemem-mcp
   ```

2. **Apple Silicon**: Make sure you download the `aarch64-apple-darwin` binary for M1/M2/M3 Macs.

### Linux

1. **Dependencies**: Ensure you have these system libraries:

   ```bash
   # Ubuntu/Debian
   sudo apt-get install -y build-essential pkg-config libssl-dev

   # Fedora/RHEL
   sudo dnf install -y gcc make pkg-config openssl-devel
   ```

2. **File Permissions**:

   ```bash
   chmod +x claudemem-mcp
   ```

### Windows

1. **Path Separator**: Use double backslashes in config file paths:

   ```json
   "command": "C:\\Users\\YourUsername\\claudemem-rust\\target\\release\\claudemem-mcp.exe"
   ```

2. **PowerShell Execution Policy**: If you have trouble running scripts:

   ```powershell
   Set-ExecutionPolicy -ExecutionPolicy RemoteSigned -Scope CurrentUser
   ```

---

## Troubleshooting

### Problem: "ClaudeMem tools not appearing"

**Cause**: Claude Desktop can't find the MCP server binary.

**Solution**:

1. Check the file path in your config is correct
2. Verify the binary exists and is executable:

   ```bash
   ls -l /usr/local/bin/claudemem-mcp  # Should show -rwxr-xr-x
   ```

3. Check Claude Desktop logs:

   - macOS: `~/Library/Logs/Claude/`
   - Windows: `%APPDATA%\Claude\logs\`
   - Linux: `~/.config/Claude/logs/`

### Problem: "Permission denied" error

**Solution**:

```bash
chmod +x /usr/local/bin/claudemem-mcp
```

### Problem: "Command not found"

**Cause**: Binary not in your PATH.

**Solution**:

```bash
# Check if binary exists
which claudemem-mcp

# If not found, add to PATH (add to ~/.bashrc or ~/.zshrc)
export PATH="/usr/local/bin:$PATH"

# Or use the full path in config
"command": "/full/path/to/claudemem-mcp"
```

### Problem: "Claude Desktop crashes on startup"

**Cause**: Invalid JSON in config file.

**Solution**:

1. Validate your JSON:

   ```bash
   cat ~/Library/Application\ Support/Claude/claude_desktop_config.json | python3 -m json.tool
   ```

2. Check for trailing commas or missing quotes

3. Use a JSON validator: https://jsonlint.com/

---

## What's Next?

Now that you have ClaudeMem installed:

1. **Read the [Integration Guide](./CLAUDE_CODE_INTEGRATION.md)** for detailed usage examples
2. **Check out [Troubleshooting](./TROUBLESHOOTING.md)** for common issues
3. **Explore the [API Reference](./mcp-api-reference.md)** for advanced features

### Quick Usage Examples

```
# Store memories
You: Remember: I prefer Rust over C++ for systems programming

# Search memories
You: What are my thoughts on programming languages?

# View timeline
You: Show me my recent memories in chronological order

# Use prompt templates
You: Use the summarize template to condense my last 5 memories
```

---

## Advanced Configuration

### Environment Variables

Customize behavior with environment variables in your config:

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "/usr/local/bin/claudemem-mcp",
      "args": ["--store-path", "~/.claudemem/store.cmem"],
      "env": {
        "RUST_LOG": "debug",              // Enable debug logging
        "CLAUDEMEM_STORE_PATH": "/custom/path/store.cmem",  // Custom store location
        "CLAUDEMEM_MAX_RESULTS": "50"     // Max search results
      }
    }
  }
}
```

### Using a Daemon (Optional)

For better performance, run ClaudeMem as a background daemon:

```bash
# Start daemon
claudemem-daemon start --port 37777

# Update config to use daemon
{
  "mcpServers": {
    "claudemem": {
      "command": "/usr/local/bin/claudemem-mcp",
      "args": ["--daemon-url", "http://localhost:37777"]
    }
  }
}
```

See [Daemon Setup Guide](./../claudemem-daemon/DAEMON_SETUP.md) for details.

---

## Uninstallation

To remove ClaudeMem:

```bash
# Remove binary
sudo rm /usr/local/bin/claudemem-mcp

# Remove data (optional)
rm -rf ~/.claudemem

# Remove from Claude Desktop config
# Edit claude_desktop_config.json and delete the "claudemem" entry from "mcpServers"
```

---

## Getting Help

- **GitHub Issues**: https://github.com/yourusername/claudemem-rust/issues
- **Documentation**: https://github.com/yourusername/claudemem-rust/blob/main/docs/README.md
- **MCP Protocol**: https://modelcontextprotocol.io/

---

**Last Updated**: 2026-02-08
**Version**: 0.1.0
