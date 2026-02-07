#!/bin/bash
# Integration test for claudemem-mcp

set -e

echo "=== ClaudeMem MCP Server Integration Test ==="
echo ""

# Build the binary
echo "1. Building claudemem-mcp..."
cargo build --release --package claudemem-mcp

MCP_BIN="./target/release/claudemem-mcp"

# Test 1: Initialize request
echo ""
echo "2. Testing initialize request..."
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"test-client","version":"1.0.0"}}}' | $MCP_BIN | jq '.'

# Test 2: List tools
echo ""
echo "3. Testing tools/list request..."
echo '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' | $MCP_BIN | jq '.'

# Test 3: Call __IMPORTANT tool (doesn't require daemon)
echo ""
echo "4. Testing __IMPORTANT tool call..."
echo '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"__IMPORTANT","arguments":{}}}' | $MCP_BIN | jq '.'

# Test 4: Invalid method (should return error)
echo ""
echo "5. Testing invalid method (should error)..."
echo '{"jsonrpc":"2.0","id":4,"method":"invalid/method"}' | $MCP_BIN | jq '.'

# Test 5: Invalid JSON (should error)
echo ""
echo "6. Testing invalid JSON (should error)..."
echo "invalid json" | $MCP_BIN 2>&1 || true

echo ""
echo "=== Integration test complete ==="
