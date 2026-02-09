# Plugin Architecture Analysis - TypeScript vs Rust

## Objective
全面分析整个代码，全面阅读./claude-mem的plugin实现，分析，如何基于plugin方式安装claudemem-rust

## TypeScript Claude-Mem Plugin Architecture

### 1. Directory Structure
```
../claude-mem/plugin/
├── .claude-plugin/
│   ├── plugin.json          # Plugin metadata
│   └── hooks/hooks.json     # Hook definitions
├── commands/                # Slash commands (/do, /make-plan)
├── hooks/                   # Additional hook scripts
├── modes/                   # 31 mode files (code.json + 30 localized variants)
├── scripts/                 # Worker and setup scripts
│   ├── setup.sh            # Dependency installation
│   ├── smart-install.js    # Auto-install Bun runtime
│   ├── bun-runner.js       # Find and execute Bun
│   ├── worker-service.cjs  # Main worker (1.8MB)
│   ├── worker-cli.js       # CLI interface
│   ├── worker-wrapper.cjs  # Process wrapper
│   ├── mcp-server.cjs      # MCP server (340KB)
│   └── context-generator.cjs
├── ui/                      # Web viewer bundle
│   ├── viewer.html
│   ├── viewer-bundle.js
│   └── assets/
├── package.json
├── CLAUDE.md
└── .mcp.json               # MCP server configuration
```

### 2. Hook System (hooks.json)
TypeScript version uses 5 hook types:

**Setup Hook** (matcher: "*")
- Runs: `setup.sh` - Installs Bun runtime and dependencies
- Timeout: 120s

**SessionStart Hook** (matcher: "startup|clear|compact")
1. `smart-install.js` - Ensures Bun is installed
2. `bun-runner.js worker-service.cjs start` - Start worker
3. `bun-runner.js worker-service.cjs hook claude-code context` - Initialize context
4. `bun-runner.js worker-service.cjs hook claude-code user-message` - Handle user messages
- Timeout: 300s for install, 60s for hooks

**UserPromptSubmit Hook**
1. Start worker service
2. `hook claude-code session-init`
- Timeout: 60s

**PostToolUse Hook** (matcher: "*")
1. Start worker service
2. `hook claude-code observation` - Capture tool usage
- Timeout: 120s

**Stop Hook**
1. Start worker service
2. `hook claude-code summarize` - Generate session summary
- Timeout: 120s

### 3. Worker Service Architecture

**Key Components:**
- **worker-service.cjs** (1.8MB) - Main Node.js/Bun worker process
  - Handles hook commands (context, user-message, session-init, observation, summarize)
  - Manages memory storage and retrieval
  - Integrates with Chroma vector DB (optional)
  - Runs as background daemon

- **mcp-server.cjs** (340KB) - MCP server implementation
  - stdio communication with Claude Code
  - Exposes tools: search, timeline, get_observations, __IMPORTANT
  - Exposes resources: sessions, summaries
  - Exposes prompts: summarize, search-help, session-context, code-analysis

- **smart-install.js** - Runtime management
  - Detects if Bun is installed
  - Auto-installs Bun if missing
  - Handles PATH issues on fresh installs

- **bun-runner.js** - Bun execution wrapper
  - Finds Bun executable (PATH + common locations)
  - Executes scripts with proper stdio handling
  - Solves fresh install PATH issues

### 4. Installation Flow

1. Claude Code discovers plugin via filesystem scan
2. Setup hook runs `setup.sh`
3. setup.sh checks for Bun runtime
4. If Bun missing, prompts user to install
5. Runs `bun install` to install dependencies
6. Creates `.install-version` marker
7. SessionStart hook initializes worker
8. Worker process starts in background
9. MCP server connects via stdio

### 5. Data Flow

```
Claude Code → Hook Event → Shell Script → bun-runner.js → worker-service.cjs
                                                          ↓
                                                    Storage (files)
                                                    MCP Server (stdio)
```

## Rust Claudemem-Rust Plugin Architecture

### 1. Directory Structure
```
.claude-plugin/
├── plugin.json              # Plugin metadata
├── CLAUDE.md                # Plugin documentation
├── INSTALL.md               # Installation guide
├── TESTING.md               # Testing guide
├── marketplace.json         # Marketplace config
├── hooks/hooks.json         # Hook definitions
├── commands/                # Slash commands (/do, /make-plan)
├── modes/                   # 31 mode files (copied from TS)
├── scripts/                 # Wrapper scripts + copied TS files
│   ├── claudemem-plugin-start.sh        # Hook wrapper
│   ├── claudemem-plugin-observation.sh  # Hook wrapper
│   ├── claudemem-plugin-summarize.sh    # Hook wrapper
│   ├── setup.sh                         # Copied from TS
│   ├── smart-install.js                 # Copied from TS
│   ├── bun-runner.js                    # Copied from TS
│   ├── worker-service.cjs               # Copied from TS
│   ├── mcp-server.cjs                   # Copied from TS
│   └── ... (other TS scripts)
└── ui/                      # Copied from TS
    ├── viewer.html
    ├── viewer-bundle.js
    └── assets/
```

### 2. Current Rust Implementation

**Hook System** (hooks.json):
- **Setup**: Calls `claudemem-plugin setup` binary
- **SessionStart**: Calls `claudemem-plugin-start.sh` wrapper
- **PostToolUse**: Calls `claudemem-plugin-observation.sh` wrapper
- **Stop**: Calls `claudemem-plugin-summarize.sh` wrapper

**Wrapper Scripts** (bash):
```bash
#!/bin/bash
INPUT=$(cat)
SESSION_ID=$(echo "$INPUT" | jq -r '.session_id // empty')
claudemem-plugin start --session-id "$SESSION_ID"
```

**Binary Architecture:**
```
claudemem-plugin (CLI)
  ├── setup       # Initialize configuration
  ├── start       # Start session
  ├── observation # Record tool usage
  └── summarize   # End session
```

**MCP Server:**
- Separate `claudemem-server` binary
- HTTP server on port 37778
- NOT integrated via .mcp.json (missing)

**Daemon:**
- `claudemem-daemon` binary
- HTTP API for storage operations
- Runs as background process

### 3. Critical Architecture Mismatch

**Problem**: Rust implementation mixes TWO approaches:

1. **Native Rust approach** (what's implemented):
   - Wrapper scripts → claudemem-plugin binary
   - Daemon process for storage
   - Separate HTTP-based MCP server

2. **TypeScript compatibility approach** (what's needed):
   - Wrapper scripts → worker-service.cjs (copied but unused)
   - Bun runtime for compatibility
   - stdio-based MCP server

**Current State:**
- ✅ Rust binaries built and working
- ✅ Hook wrappers call Rust binaries
- ❌ MCP server NOT integrated via .mcp.json
- ❌ worker-service.cjs copied but not used
- ❌ No Bun runtime integration
- ❌ Duplicate scripts (Rust + TS versions coexist)

## Installation Analysis

### TypeScript Installation Method

**Option 1: Claude Code Marketplace** (Recommended)
```bash
# Claude Code automatically installs from marketplace
# Plugin discovered at: ~/.claude/plugins/marketplaces/thedotmack/claude-mem
```

**Option 2: Manual Installation**
```bash
# Clone repository
git clone https://github.com/thedotmack/claude-mem.git
cd claude-mem/plugin

# Copy to Claude Code plugins directory
cp -r . ~/.claude/plugins/claude-mem

# Claude Code will discover and run setup hook automatically
```

**Dependencies:**
- Bun runtime (auto-installed by smart-install.js)
- Node modules (installed by setup.sh)

### Rust Installation Challenges

**Current State:**
- NO native Rust installation method exists
- Relies on copying TypeScript structure
- Mixed architecture creates confusion

**Why Plugin Installation Won't Work:**

1. **Missing .mcp.json integration**
   - TypeScript: `.mcp.json` points to `scripts/mcp-server.cjs`
   - Rust: NO `.mcp.json` in `.claude-plugin/`
   - MCP server runs as HTTP daemon, not stdio

2. **Hook mismatch**
   - TypeScript hooks call Node.js/Bun scripts
   - Rust hooks call wrapper scripts → Rust binaries
   - Different execution model

3. **Runtime confusion**
   - TypeScript requires Bun runtime
   - Rust requires compiled binaries
   - Can't mix both approaches

4. **File duplication**
   - Scripts directory contains both Rust wrappers and TS originals
   - Users don't know which are actually used
   - Maintenance nightmare

## Recommended Installation Strategy

### Strategy 1: Pure Rust Plugin (RECOMMENDED)

**Approach:** Create native Rust plugin that doesn't depend on TypeScript files

**Structure:**
```
.claude-plugin/
├── plugin.json
├── CLAUDE.md
├── INSTALL.md
├── hooks/
│   └── hooks.json          # Call Rust binaries directly
├── commands/
│   ├── do.md
│   └── make-plan.md
├── modes/
│   └── *.json              # Keep modes (JSON is universal)
├── scripts/
│   ├── setup-rust.sh       # Rust-specific setup
│   └── install-daemon.sh   # Daemon installation
└── bin/
    ├── claudemem-daemon    # Compiled binary
    ├── claudemem-server    # MCP server (stdio mode)
    └── claudemem-plugin    # Hook commands
```

**hooks.json:**
```json
{
  "hooks": {
    "Setup": [
      {
        "hooks": [{
          "type": "command",
          "command": "${CLAUDE_PLUGIN_ROOT}/scripts/setup-rust.sh",
          "timeout": 120
        }]
      }
    ],
    "SessionStart": [
      {
        "hooks": [{
          "type": "command",
          "command": "${CLAUDE_PLUGIN_ROOT}/bin/claudemem-plugin start",
          "timeout": 60
        }]
      }
    ],
    "PostToolUse": [
      {
        "matcher": "*",
        "hooks": [{
          "type": "command",
          "command": "${CLAUDE_PLUGIN_ROOT}/bin/claudemem-plugin observation",
          "timeout": 120
        }]
      }
    ],
    "Stop": [
      {
        "hooks": [{
          "type": "command",
          "command": "${CLAUDE_PLUGIN_ROOT}/bin/claudemem-plugin summarize",
          "timeout": 120
        }]
      }
    ]
  }
}
```

**.mcp.json:**
```json
{
  "mcpServers": {
    "claudemem": {
      "type": "stdio",
      "command": "${CLAUDE_PLUGIN_ROOT}/bin/claudemem-server",
      "args": ["--mode", "stdio"]
    }
  }
}
```

**setup-rust.sh:**
```bash
#!/bin/bash
# Check for Rust and Cargo
if ! command -v cargo &>/dev/null; then
    echo "Error: Rust not installed. Please install from https://rustup.rs/"
    exit 1
fi

# Pre-compiled binaries could be bundled here
# Or compile from source if needed

echo "✓ Claudemem-rust plugin ready"
```

**Installation Steps:**
```bash
# Option A: Pre-built binaries (RELEASE)
wget https://github.com/xxx/claudemem-rust/releases/latest/download/claudemem-rust-macos.tar.gz
tar -xzf claudemem-rust-macos.tar.gz
cp -r claudemem-rust ~/.claude/plugins/

# Option B: Build from source
git clone https://github.com/xxx/claudemem-rust.git
cd claudemem-rust
cargo build --release
mkdir -p ~/.claude/plugins/claudemem-rust/bin
cp -r .claude-plugin/* ~/.claude/plugins/claudemem-rust/
cp target/release/claudemem-* ~/.claude/plugins/claudemem-rust/bin/
```

**Advantages:**
- ✅ Pure Rust, no Node.js/Bun dependency
- ✅ 10x faster startup, 8x less memory
- ✅ Single source of truth
- ✅ Easy to install and maintain
- ✅ Clear architecture

**Disadvantages:**
- ❌ Requires pre-built binaries or Rust toolchain
- ❌ Deviates from TypeScript structure
- ❌ May confuse users expecting TS compatibility

### Strategy 2: Hybrid Plugin (TypeScript Compatibility)

**Approach:** Keep TypeScript structure, use Rust binaries as backend

**Structure:**
```
.claude-plugin/
├── plugin.json
├── .mcp.json              # stdio MCP server
├── hooks/hooks.json       # Call wrapper scripts
├── scripts/
│   ├── setup.sh          # Install Bun + Rust binaries
│   ├── wrapper-*.sh      # Call Rust binaries via HTTP API
│   └── mcp-server.cjs    # Lightweight proxy to Rust backend
└── bin/
    └── claudemem-*       # Rust binaries
```

**How it works:**
1. setup.sh ensures Bun is installed AND downloads Rust binaries
2. Wrapper scripts call Rust binaries via HTTP API
3. mcp-server.cjs acts as lightweight stdio proxy to Rust backend
4. User sees TypeScript-style plugin, gets Rust performance

**Advantages:**
- ✅ Compatible with existing TypeScript ecosystem
- ✅ Users get expected file structure
- ✅ Rust performance benefits
- ✅ Gradual migration path

**Disadvantages:**
- ❌ Still requires Bun runtime
- ❌ Complex architecture (2 runtimes)
- ❌ More maintenance overhead
- ❌ Confusing for contributors

### Strategy 3: Standalone MCP Server (Simplest)

**Approach:** Forget plugin hooks, use as pure MCP server

**Configuration:**
```json
// ~/.claude-code/mcp_servers.json
{
  "mcpServers": {
    "claudemem-rust": {
      "command": "/path/to/claudemem-server",
      "args": ["--store", "/path/to/store.cmem"]
    }
  }
}
```

**Advantages:**
- ✅ Simplest installation
- ✅ No plugin overhead
- ✅ Works with any MCP client
- ✅ Pure Rust implementation

**Disadvantages:**
- ❌ No hooks (no auto context capture)
- ❌ Manual operation required
- ❌ Not a "plugin" in Claude Code sense
- ❌ Loses key automation features

## Final Recommendation

**For claudemem-rust v0.1.0:**

Use **Strategy 1 (Pure Rust Plugin)** with these steps:

1. **Add stdio mode to claudemem-server**
   - Current: HTTP server only
   - Add: `--mode stdio` flag for JSON-RPC over stdin/stdout

2. **Create .mcp.json** in `.claude-plugin/`
   - Points to `bin/claudemem-server`
   - Uses stdio mode

3. **Simplify hooks.json**
   - Call binaries directly (no wrapper scripts needed)
   - Remove unnecessary wrappers

4. **Clean up scripts/** directory
   - Remove copied TypeScript files
   - Keep only setup-rust.sh

5. **Bundle pre-built binaries**
   - macOS (Intel + ARM)
   - Linux (glibc + musl)
   - Windows (MSVC)

6. **Update INSTALL.md** with clear instructions:
   ```bash
   # Download and extract
   tar -xzf claudemem-rust-v0.1.0-macos.tar.gz
   cd claudemem-rust

   # Install to Claude Code plugins
   ./install.sh ~/.claude/plugins/claudemem-rust

   # Restart Claude Code - plugin auto-discovered
   ```

7. **Create release artifacts**
   - Source tarball
   - Platform-specific binaries
   - Checksums for verification

**For v0.2.0:**

Consider Strategy 2 (Hybrid) if TypeScript ecosystem compatibility becomes important for adoption.

## Key Takeaways

1. **TypeScript claude-mem** = Bun runtime + worker service + stdio MCP
2. **Rust claudemem-rust** = Native binaries + HTTP daemon (currently)
3. **Installation gap** = No stdio MCP mode + bundled binaries
4. **Solution** = Add stdio mode + pre-built binaries + clean plugin structure
5. **Priority** = Pure Rust implementation over hybrid approach

## Next Steps

1. Implement stdio mode in claudemem-server
2. Create .mcp.json configuration
3. Build and bundle platform binaries
4. Clean up .claude-plugin/ directory
5. Update installation documentation
6. Create GitHub release with artifacts
7. Test end-to-end installation flow
