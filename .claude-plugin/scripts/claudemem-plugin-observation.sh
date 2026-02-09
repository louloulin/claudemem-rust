#!/bin/bash
# Wrapper script for claudemem-plugin observation command
# This script is called by Claude Code after each tool use

# Get plugin root directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PLUGIN_ROOT="$(dirname "$SCRIPT_DIR")"
BINARY_PATH="$PLUGIN_ROOT/bin/claudemem-plugin"

# Read JSON from stdin
INPUT=$(cat)

# Extract fields using jq
SESSION_ID=$(echo "$INPUT" | jq -r '.session_id // empty')
TOOL_NAME=$(echo "$INPUT" | jq -r '.tool_name // empty')
TOOL_INPUT=$(echo "$INPUT" | jq -c '.tool_input // {}')
TOOL_RESPONSE=$(echo "$INPUT" | jq -c '.tool_response // {}')
TIMESTAMP=$(echo "$INPUT" | jq -r '.timestamp // empty')

# Call the claudemem-plugin binary with the observation command
if [ -n "$SESSION_ID" ] && [ -n "$TOOL_NAME" ]; then
    "$BINARY_PATH" observation \
        --session-id "$SESSION_ID" \
        --tool "$TOOL_NAME" \
        --input "$TOOL_INPUT" \
        --output "$TOOL_RESPONSE" \
        ${TIMESTAMP:+--timestamp "$TIMESTAMP"}
fi
