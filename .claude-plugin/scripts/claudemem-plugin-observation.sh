#!/bin/bash
# Wrapper script for claudemem-plugin observation command
# This script is called by Claude Code after each tool use

# Read JSON from stdin
INPUT=$(cat)

# Extract fields using jq
SESSION_ID=$(echo "$INPUT" | jq -r '.session_id // empty')
TOOL_NAME=$(echo "$INPUT" | jq -r '.tool_name // empty')
TOOL_INPUT=$(echo "$INPUT" | jq -r '.tool_input // empty')
TOOL_RESPONSE=$(echo "$INPUT" | jq -r '.tool_response // empty')

# Call the claudemem-plugin binary with the observation command
claudemem-plugin observation \
    --session-id "$SESSION_ID" \
    --tool-name "$TOOL_NAME" \
    --tool-input "$TOOL_INPUT" \
    --tool-response "$TOOL_RESPONSE"
