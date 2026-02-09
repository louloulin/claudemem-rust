# ClaudeMem Plugin Testing Guide

This guide covers testing the ClaudeMem plugin with Claude Code.

## Prerequisites Check

Before testing, verify:

1. **Daemon is running**:
   ```bash
   curl http://localhost:37778/health
   ```
   Expected: `{"status":"ok","version":"0.1.0"}`

2. **Plugin binary is in PATH**:
   ```bash
   which claudemem-plugin
   ```
   Expected: `/path/to/claudemem-rust/target/debug/claudemem-plugin`

3. **jq is available**:
   ```bash
   which jq
   ```
   Expected: `/usr/local/bin/jq` or similar

4. **Wrapper scripts are executable**:
   ```bash
   ls -la target/debug/claudemem-plugin-*.sh
   ```
   Expected: All scripts have `-rwxr-xr-x` permissions

## Manual Hook Testing

Test each hook individually with sample JSON input:

### 1. Setup Hook

```bash
claudemem-plugin setup
```

Expected output:
```json
{"status":"ok","message":"Plugin initialized","config_path":"/Users/username/.claude-mem/config.toml","daemon_running":true}
```

### 2. SessionStart Hook

```bash
echo '{"session_id":"test-123","transcript_path":"/tmp/test.jsonl","cwd":"/tmp"}' | \
  ./target/debug/claudemem-plugin-start.sh
```

Expected: Session creation attempt (may fail with test data, but hook executes)

### 3. PostToolUse Hook

```bash
echo '{"session_id":"test-123","tool_name":"Write","tool_input":{"file_path":"/tmp/test.txt","content":"hello"},"tool_response":{"filePath":"/tmp/test.txt","success":true}}' | \
  ./target/debug/claudemem-plugin-observation.sh
```

Expected: Observation creation attempt (may fail with test data, but hook executes)

### 4. Stop Hook

```bash
echo '{"session_id":"test-123","transcript_path":"/tmp/test.jsonl","cwd":"/tmp"}' | \
  ./target/debug/claudemem-plugin-summarize.sh
```

Expected: Summary generation attempt

## Integration Testing with Claude Code

### Method 1: Enable Plugin in Current Project

The plugin is already in the current project (`.claude-plugin/` exists).

1. Start Claude Code in the current directory:
   ```bash
   cd /path/to/claudemem-rust
   claude
   ```

2. Claude Code will automatically load plugins from `.claude-plugin/`

3. Test the plugin by:
   - Starting a new session
   - Using tools (Read, Write, Bash)
   - Ending the session

4. Check debug output:
   ```bash
   claude --debug
   ```

   Look for lines like:
   ```
   [DEBUG] Executing hooks for SessionStart
   [DEBUG] Found 1 hook matchers in settings
   [DEBUG] Matched 1 hooks for query "SessionStart"
   ```

### Method 2: Test with /hooks Command

In Claude Code, run:

```
/hooks
```

This will show the hooks manager with:
- `[Plugin]` prefix for plugin hooks
- Hook status (active/inactive)
- Hook configuration

### Method 3: Verify Plugin Metadata

Check that the plugin is loaded:

```bash
cat .claude-plugin/plugin.json
```

Expected:
```json
{
  "name": "claudemem-rust",
  "version": "0.1.0",
  "description": "Persistent memory system for Claude Code (Rust implementation)"
}
```

## Automated Testing Script

Create a test script to verify all hooks:

```bash
#!/bin/bash
# test-hooks.sh

echo "Testing ClaudeMem Plugin Hooks..."
echo

# Test 1: Setup hook
echo "1. Testing Setup hook..."
claudemem-plugin setup
echo

# Test 2: SessionStart hook
echo "2. Testing SessionStart hook..."
echo '{"session_id":"test-123","transcript_path":"/tmp/test.jsonl","cwd":"/tmp"}' | \
  ./target/debug/claudemem-plugin-start.sh
echo

# Test 3: PostToolUse hook
echo "3. Testing PostToolUse hook..."
echo '{"session_id":"test-123","tool_name":"Write","tool_input":{"file_path":"/tmp/test.txt","content":"hello"},"tool_response":{"filePath":"/tmp/test.txt","success":true}}' | \
  ./target/debug/claudemem-plugin-observation.sh
echo

# Test 4: Stop hook
echo "4. Testing Stop hook..."
echo '{"session_id":"test-123","transcript_path":"/tmp/test.jsonl","cwd":"/tmp"}' | \
  ./target/debug/claudemem-plugin-summarize.sh
echo

echo "Hook testing complete!"
```

Run with:
```bash
chmod +x test-hooks.sh
./test-hooks.sh
```

## Expected Behavior

### Successful Plugin Load

When Claude Code starts with the plugin:

1. **Setup hook runs**:
   - Daemon health check performed
   - Config file created if needed
   - Status: OK

2. **SessionStart hook runs**:
   - New session created in daemon
   - Session ID tracked
   - Status: OK

3. **PostToolUse hook runs** (after each tool):
   - Tool usage recorded
   - Input/output stored
   - Status: OK

4. **Stop hook runs**:
   - Session summary generated
   - Data persisted to store
   - Status: OK

### Debug Output

Enable debug mode to see hook execution:

```bash
claude --debug
```

Look for:
- `[DEBUG] Executing hooks for <EventType>`
- `[DEBUG] Found N hook matchers`
- `[DEBUG] Matched N hooks`
- `[DEBUG] Executing hook command: <command>`
- `[DEBUG] Hook command completed with status 0`

## Troubleshooting

### Plugin Not Loading

1. Check `.claude-plugin` directory structure:
   ```bash
   tree .claude-plugin
   ```
   Expected:
   ```
   .claude-plugin/
   ├── plugin.json
   ├── hooks/
   │   └── hooks.json
   ├── CLAUDE.md
   ├── INSTALL.md
   └── TESTING.md
   ```

2. Verify plugin.json is valid JSON:
   ```bash
   jq '.' .claude-plugin/plugin.json
   ```

3. Verify hooks.json is valid JSON:
   ```bash
   jq '.' .claude-plugin/hooks/hooks.json
   ```

### Hooks Not Executing

1. Check wrapper scripts exist and are executable:
   ```bash
   ls -la target/debug/claudemem-plugin-*.sh
   ```

2. Test wrapper scripts manually:
   ```bash
   echo '{}' | ./target/debug/claudemem-plugin-start.sh
   ```

3. Check daemon is running:
   ```bash
   curl http://localhost:37778/health
   ```

### JSON Parsing Errors

1. Verify jq is installed:
   ```bash
   which jq
   ```

2. Test jq manually:
   ```bash
   echo '{"test":"value"}' | jq '.test'
   ```

Expected output: `"value"`

## Performance Testing

Measure hook execution time:

```bash
# Time the setup hook
time claudemem-plugin setup

# Time the SessionStart hook
time echo '{"session_id":"test","transcript_path":"/tmp/test.jsonl","cwd":"/tmp"}' | \
  ./target/debug/claudemem-plugin-start.sh

# Time the PostToolUse hook
time echo '{"session_id":"test","tool_name":"Write","tool_input":{},"tool_response":{}}' | \
  ./target/debug/claudemem-plugin-observation.sh
```

Expected: All hooks should complete in < 1 second

## Next Steps

After successful testing:

1. ✅ Plugin hooks execute correctly
2. ✅ Data is stored in `~/.claude-mem/store.cmem`
3. ✅ Daemon API responds correctly
4. ✅ No errors in debug output
5. ✅ Ready for production use

## Additional Resources

- [Claude Code Hooks Documentation](https://code.claude.com/docs/en/hooks)
- [Installation Guide](./INSTALL.md)
- [Plugin Documentation](./CLAUDE.md)
- [Main Repository](https://github.com/yourusername/claudemem-rust)
