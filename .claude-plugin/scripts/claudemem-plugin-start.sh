#!/bin/bash
# Wrapper script for claudemem-plugin start command
# This script is called by Claude Code at session start

# Get plugin root directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PLUGIN_ROOT="$(dirname "$SCRIPT_DIR")"
BINARY_PATH="$PLUGIN_ROOT/bin/claudemem-plugin"

# Read JSON from stdin
INPUT=$(cat)

# Extract session_id using jq
SESSION_ID=$(echo "$INPUT" | jq -r '.session_id // empty')
SESSION_FILE=$(echo "$INPUT" | jq -r '.session_file // empty')
WORKSPACE=$(echo "$INPUT" | jq -r '.workspace // empty')

# Default values if not provided
if [ -z "$SESSION_FILE" ]; then
    SESSION_FILE="${CLAUDE_SESSION_FILE:-${HOME}/.claude-code/sessions/${SESSION_ID}.json}"
fi

if [ -z "$WORKSPACE" ]; then
    WORKSPACE="${CLAUDE_WORKSPACE:-$(pwd)}"
fi

# Call the claudemem-plugin binary with the start command
if [ -n "$SESSION_ID" ]; then
    "$BINARY_PATH" start \
        --session-id "$SESSION_ID" \
        --session-file "$SESSION_FILE" \
        --workspace "$WORKSPACE"
else
    # If no session_id provided, try to get it from Claude Code environment
    echo "Warning: No session_id provided, skipping session start"
fi
