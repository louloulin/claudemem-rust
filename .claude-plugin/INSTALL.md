# ClaudeMem Plugin Installation Guide

This guide will help you install and configure the ClaudeMem plugin for Claude Code.

## Prerequisites

1. **Rust toolchain** (for building from source):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **jq** (for JSON parsing in hooks):
   ```bash
   # macOS
   brew install jq
   
   # Linux
   sudo apt-get install jq  # Ubuntu/Debian
   sudo yum install jq      # CentOS/RHEL
   ```

## Installation Steps

### 1. Build the Plugin

From the claudemem-rust repository root:

```bash
# Build in release mode for better performance
cargo build --release -p claudemem-plugin

# Or build in debug mode for development
cargo build -p claudemem-plugin
```

### 2. Add Binary to PATH

Add the plugin binary to your PATH:

```bash
# For release builds
export PATH="$PATH:/path/to/claudemem-rust/target/release"

# For debug builds
export PATH="$PATH:/path/to/claudemem-rust/target/debug"

# Add to your shell profile (~/.zshrc or ~/.bashrc) for persistence
echo 'export PATH="$PATH:/path/to/claudemem-rust/target/release"' >> ~/.zshrc
```

### 3. Copy Plugin to Your Project

```bash
# Copy the entire .claude-plugin directory to your project
cp -r /path/to/claudemem-rust/.claude-plugin /path/to/your/project/
```

### 4. Start the ClaudeMem Daemon

The plugin requires the ClaudeMem daemon to be running:

```bash
# Set environment variables
export CLAUDEMEM_STORE=~/.claude-mem/store.cmem
export CLAUDEMEM_PORT=37778

# Start the daemon
claudemem-server

# Or run in background
claudemem-server > /tmp/claudemem-server.log 2>&1 &
```

### 5. Verify Installation

Test that the plugin binary works:

```bash
claudemem-plugin --help
claudemem-plugin setup
```

Expected output:
```json
{"status":"ok","message":"Plugin initialized","config_path":"/Users/username/.claude-mem/config.toml"}
```

## Usage

Once installed, the plugin will automatically:

1. **Initialize** when you start Claude Code (Setup hook)
2. **Create sessions** when you start a new conversation (SessionStart hook)
3. **Record tool usage** when you use tools like Read, Write, Bash (PostToolUse hook)
4. **Generate summaries** when you end the session (Stop hook)

### Slash Commands

The plugin provides two powerful slash commands for orchestrating complex workflows:

#### `/do` - Execute Plans with Subagents

Execute a task using an orchestrator workflow that deploys specialized subagents:

```
User: /do implement JWT authentication
```

The orchestrator will:
- Break down the task into phases
- Deploy subagents for each phase
- Verify completion before proceeding
- Commit each verified phase

#### `/make-plan` - Create Implementation Plans

Generate structured implementation plans with documentation discovery:

```
User: /make-plan add JWT authentication to the API
```

The planner will:
- Perform Phase 0 documentation discovery
- Create phased implementation plan
- Define verification criteria
- Specify anti-patterns to avoid

### Modes

Activate the **"Code Development"** mode to categorize your work:

- **Observation Types**: Bug Fix 🔴, Feature 🟣, Refactor 🔄, Change ✅, Discovery 🔵, Decision ⚖️
- **Concept Tags**: authentication, database, api, testing, deployment, security, performance, and more

When you create memories or observations in this mode, Claude Code will suggest relevant types and tags based on the active mode.

### Manual Commands

You can also use the plugin commands manually:

```bash
# Initialize plugin configuration
claudemem-plugin setup

# Start a new session
claudemem-plugin start --session-id <id> --session-file <path> --workspace <dir>

# Record a tool observation
claudemem-plugin observation --session-id <id> --tool <name> --input <json> --output <json>

# Generate session summary
claudemem-plugin summarize --session-id <id>
```

## Troubleshooting

### Plugin not loading

1. Check that the `.claude-plugin` directory exists in your project
2. Verify the plugin structure:
   ```
   .claude-plugin/
   ├── plugin.json
   ├── hooks/
   │   └── hooks.json
   └── CLAUDE.md
   ```

### Hooks failing

1. Check that `claudemem-plugin` is in your PATH:
   ```bash
   which claudemem-plugin
   ```

2. Verify the daemon is running:
   ```bash
   curl http://localhost:37778/health
   ```

3. Check hook execution logs:
   ```bash
   # Run Claude Code with debug mode
   claude --debug
   ```

### Permission denied on wrapper scripts

Make sure the wrapper scripts are executable:

```bash
chmod +x /path/to/claudemem-rust/target/debug/claudemem-plugin-*.sh
```

### jq not found

Install jq using your package manager:

```bash
# macOS
brew install jq

# Linux (Ubuntu/Debian)
sudo apt-get install jq

# Linux (CentOS/RHEL)
sudo yum install jq
```

## Configuration

The plugin stores configuration in `~/.claude-mem/config.toml`:

```toml
# Default configuration
store_path = "~/.claude-mem/store.cmem"
daemon_port = 37778
```

You can customize these settings by editing the file directly.

## Data Storage

All conversation data is stored in:

- **Store file**: `~/.claude-mem/store.cmem`
- **Config file**: `~/.claude-mem/config.toml`

To backup your data, simply copy the `~/.claude-mem` directory.

## Uninstallation

To remove the plugin:

```bash
# Remove from your project
rm -rf /path/to/your/project/.claude-plugin

# Stop the daemon
pkill claudemem-server

# Optionally remove data
rm -rf ~/.claude-mem
```

## Next Steps

- See [CLAUDE.md](./CLAUDE.md) for plugin features
- See [hooks.json](./hooks/hooks.json) for hook configuration
- Visit the main repository for more information

## Support

For issues or questions:
- Check the main repository: https://github.com/yourusername/claudemem-rust
- Review debug logs: `claude --debug`
