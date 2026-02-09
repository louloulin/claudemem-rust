#!/bin/bash
# Wrapper script for claudemem-plugin start command
# This script is called by Claude Code at session start

# Read JSON from stdin
INPUT=$(cat)

# Extract session_id using jq
SESSION_ID=$(echo "$INPUT" | jq -r '.session_id // empty')

# Call the claudemem-plugin binary with the start command
if [ -n "$SESSION_ID" ]; then
    claudemem-plugin start --session-id "$SESSION_ID"
else
    claudemem-plugin start
fi
