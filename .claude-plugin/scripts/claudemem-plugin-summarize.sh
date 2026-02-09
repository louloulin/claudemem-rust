#!/bin/bash
# Wrapper script for claudemem-plugin summarize command
# This script is called by Claude Code at session stop

# Get plugin root directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PLUGIN_ROOT="$(dirname "$SCRIPT_DIR")"
BINARY_PATH="$PLUGIN_ROOT/bin/claudemem-plugin"

# Read JSON from stdin
INPUT=$(cat)

# Extract session_id using jq
SESSION_ID=$(echo "$INPUT" | jq -r '.session_id // empty')

# Call the claudemem-plugin binary with the summarize command
if [ -n "$SESSION_ID" ]; then
    "$BINARY_PATH" summarize --session-id "$SESSION_ID"
else
    "$BINARY_PATH" summarize
fi
