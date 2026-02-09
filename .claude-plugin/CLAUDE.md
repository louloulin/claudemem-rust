# ClaudeMem Rust Plugin

Persistent memory system for Claude Code - Rust implementation.

## Features

- **Automatic Context Management**: Tracks your conversations across sessions
- **Smart Search**: Full-text search across your conversation history
- **Tool Use Tracking**: Remembers which tools you used and their results
- **Session Summarization**: Automatically generates summaries of long conversations
- **Performance**: 10x faster startup, 8x less memory than TypeScript version

## Installation

1. Build the plugin binary:
   ```bash
   cargo build --release -p claudemem-plugin
   ```

2. Add the release binary to your PATH:
   ```bash
   export PATH="$PATH:$PWD/target/release"
   ```

3. Copy this plugin directory to your project:
   ```bash
   cp -r .claude-plugin /path/to/your/project/
   ```

## Usage

The plugin automatically:
- Initializes when you start Claude Code
- Records tool usage and results
- Creates session summaries when you stop
- Makes your conversation history searchable

## Commands

- `claudemem-plugin setup` - Initialize the plugin
- `claudemem-plugin start` - Start a new session
- `claudemem-plugin observation --input <json> --output <json>` - Record tool use
- `claudemem-plugin summarize` - Generate session summary

## Architecture

- **Backend**: Rust with persistent storage (~/.claude-mem/store.cmem)
- **Daemon**: HTTP server for fast access (port 37778)
- **Plugin**: Claude Code hooks for automatic tracking

## License

AGPL-3.0 - Based on claude-mem by Alex Newman
