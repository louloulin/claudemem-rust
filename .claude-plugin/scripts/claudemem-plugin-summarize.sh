#!/bin/bash
# Wrapper script for claudemem-plugin summarize command
# This script is called by Claude Code at session stop

# Read JSON from stdin
INPUT=$(cat)

# Extract session_id using jq
SESSION_ID=$(echo "$INPUT" | jq -r '.session_id // empty')

# Call the claudemem-plugin binary with the summarize command
if [ -n "$SESSION_ID" ]; then
    claudemem-plugin summarize --session-id "$SESSION_ID"
else
    claudemem-plugin summarize
fi
