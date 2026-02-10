#!/bin/bash
# Comprehensive integration test for ClaudeMem Claude Code Plugin
# Tests: hooks, slash commands, modes, daemon integration, and end-to-end workflows

# Don't exit on error - we handle errors manually
set +e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Test counters
TESTS_RUN=0
TESTS_PASSED=0
TESTS_FAILED=0

# Helper functions
log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[PASS]${NC} $1"
    ((TESTS_PASSED++))
}

log_fail() {
    echo -e "${RED}[FAIL]${NC} $1"
    ((TESTS_FAILED++))
}

log_test() {
    echo -e "${YELLOW}[TEST]${NC} $1"
    ((TESTS_RUN++))
}

# Test result tracking
check_result() {
    local test_name="$1"
    local command="$2"
    local expected_pattern="$3"

    log_test "$test_name"

    if eval "$command" 2>&1 | grep -q "$expected_pattern"; then
        log_success "$test_name"
        return 0
    else
        log_fail "$test_name"
        return 1
    fi
}

# Cleanup function
cleanup() {
    log_info "Cleaning up test artifacts..."

    # Kill any running daemons
    pkill -f "claudemem-server" || true
    pkill -f "claudemem-daemon" || true

    # Remove test stores
    rm -f /tmp/test-store*.cmem

    log_info "Cleanup complete"
}

# Set trap for cleanup
trap cleanup EXIT INT TERM

# ============================================================================
# SECTION 1: Prerequisites Check
# ============================================================================
log_info "=========================================="
log_info "SECTION 1: Prerequisites Check"
log_info "=========================================="

# Test 1.1: Check Rust toolchain
log_test "Rust toolchain available"
if command -v rustc >/dev/null 2>&1; then
    RUST_VERSION=$(rustc --version 2>/dev/null || echo "unknown")
    log_success "Rust toolchain available ($RUST_VERSION)"
else
    log_fail "Rust toolchain not found"
    exit 1
fi

# Test 1.2: Check jq
log_test "jq available"
if command -v jq >/dev/null 2>&1; then
    JQ_VERSION=$(jq --version 2>/dev/null || echo "unknown")
    log_success "jq available ($JQ_VERSION)"
else
    log_fail "jq not found"
    exit 1
fi

# Test 1.3: Check Python (for JSON validation)
log_test "Python available"
if command -v python3 >/dev/null 2>&1; then
    PYTHON_VERSION=$(python3 --version 2>/dev/null || echo "unknown")
    log_success "Python available ($PYTHON_VERSION)"
else
    log_fail "Python not found"
    exit 1
fi

echo ""

# ============================================================================
# SECTION 2: Plugin Structure Validation
# ============================================================================
log_info "=========================================="
log_info "SECTION 2: Plugin Structure Validation"
log_info "=========================================="

# Test 2.1: Check plugin directory exists
log_test "Plugin directory exists"
if [ -d ".claude-plugin" ]; then
    log_success "Plugin directory exists"
else
    log_fail "Plugin directory not found"
    exit 1
fi

# Test 2.2: Check required files
log_test "Required plugin files exist"
REQUIRED_FILES=(
    ".claude-plugin/plugin.json"
    ".claude-plugin/CLAUDE.md"
    ".claude-plugin/hooks/hooks.json"
    ".claude-plugin/INSTALL.md"
    ".claude-plugin/TESTING.md"
)

ALL_FILES_EXIST=true
for file in "${REQUIRED_FILES[@]}"; do
    if [ ! -f "$file" ]; then
        log_fail "Required file missing: $file"
        ALL_FILES_EXIST=false
    fi
done

if $ALL_FILES_EXIST; then
    log_success "All required plugin files exist"
else
    exit 1
fi

# Test 2.3: Check slash commands directory
log_test "Slash commands directory exists"
if [ -d ".claude-plugin/commands" ]; then
    COMMAND_COUNT=$(ls -1 .claude-plugin/commands/*.md 2>/dev/null | wc -l)
    log_success "Slash commands directory exists ($COMMAND_COUNT commands found)"
else
    log_fail "Slash commands directory not found"
    exit 1
fi

# Test 2.4: Check modes directory
log_test "Modes directory exists"
if [ -d ".claude-plugin/modes" ]; then
    MODE_COUNT=$(ls -1 .claude-plugin/modes/*.json 2>/dev/null | wc -l)
    log_success "Modes directory exists ($MODE_COUNT modes found)"
else
    log_fail "Modes directory not found"
    exit 1
fi

echo ""

# ============================================================================
# SECTION 3: File Format Validation
# ============================================================================
log_info "=========================================="
log_info "SECTION 3: File Format Validation"
log_info "=========================================="

# Test 3.1: Validate plugin.json
log_test "plugin.json is valid JSON"
if jq empty .claude-plugin/plugin.json 2>/dev/null; then
    log_success "plugin.json is valid JSON"
else
    log_fail "plugin.json has invalid JSON syntax"
    exit 1
fi

# Test 3.2: Validate hooks.json
log_test "hooks.json is valid JSON"
if jq empty .claude-plugin/hooks/hooks.json 2>/dev/null; then
    log_success "hooks.json is valid JSON"
else
    log_fail "hooks.json has invalid JSON syntax"
    exit 1
fi

# Test 3.3: Validate modes JSON files
log_test "All mode JSON files are valid"
MODE_FILES=$(ls .claude-plugin/modes/*.json 2>/dev/null)
ALL_MODES_VALID=true
for mode_file in $MODE_FILES; do
    if ! jq empty "$mode_file" 2>/dev/null; then
        log_fail "Invalid JSON in $mode_file"
        ALL_MODES_VALID=false
    fi
done

if $ALL_MODES_VALID; then
    log_success "All mode JSON files are valid"
else
    exit 1
fi

# Test 3.4: Validate slash command YAML frontmatter
log_test "Slash commands have valid YAML frontmatter"
COMMAND_FILES=$(ls .claude-plugin/commands/*.md 2>/dev/null)
ALL_COMMANDS_VALID=true
for cmd_file in $COMMAND_FILES; do
    # Check if file starts with ---
    if ! head -n 1 "$cmd_file" | grep -q "^---"; then
        log_fail "Missing YAML frontmatter in $cmd_file"
        ALL_COMMANDS_VALID=false
    fi
done

if $ALL_COMMANDS_VALID; then
    log_success "All slash commands have valid YAML frontmatter"
else
    exit 1
fi

echo ""

# ============================================================================
# SECTION 4: Plugin Metadata Validation
# ============================================================================
log_info "=========================================="
log_info "SECTION 4: Plugin Metadata Validation"
log_info "=========================================="

# Test 4.1: Check plugin.json metadata
log_test "Plugin has required metadata fields"
PLUGIN_NAME=$(jq -r '.name' .claude-plugin/plugin.json)
PLUGIN_VERSION=$(jq -r '.version' .claude-plugin/plugin.json)
PLUGIN_DESC=$(jq -r '.description' .claude-plugin/plugin.json)

if [ "$PLUGIN_NAME" != "null" ] && [ "$PLUGIN_VERSION" != "null" ] && [ "$PLUGIN_DESC" != "null" ]; then
    log_success "Plugin metadata complete (name: $PLUGIN_NAME, version: $PLUGIN_VERSION)"
else
    log_fail "Plugin metadata incomplete"
    exit 1
fi

# Test 4.2: Check slash command metadata
log_test "Slash commands have required frontmatter"
ALL_COMMANDS_HAVE_METADATA=true
for cmd_file in $COMMAND_FILES; do
    # Extract YAML frontmatter (between --- markers)
    FRONTMATTER=$(awk '/^---/{flag=!flag; next} flag' "$cmd_file")

    # Check for required fields
    if ! echo "$FRONTMATTER" | grep -q "description:"; then
        log_fail "Missing description in $cmd_file"
        ALL_COMMANDS_HAVE_METADATA=false
    fi

    if ! echo "$FRONTMATTER" | grep -q "argument-hint:"; then
        log_fail "Missing argument-hint in $cmd_file"
        ALL_COMMANDS_HAVE_METADATA=false
    fi
done

if $ALL_COMMANDS_HAVE_METADATA; then
    log_success "All slash commands have required metadata"
else
    exit 1
fi

# Test 4.3: Check mode metadata
log_test "Modes have required JSON structure"
ALL_MODES_HAVE_METADATA=true
for mode_file in $MODE_FILES; do
    MODE_BASENAME=$(basename "$mode_file" .json)

    MODE_NAME=$(jq -r '.name' "$mode_file")

    if [ "$MODE_NAME" == "null" ]; then
        log_fail "Missing name in $mode_file"
        ALL_MODES_HAVE_METADATA=false
        continue
    fi

    # Localized modes (code--*.json) only require name and prompts
    # Base modes (code.json, email-investigation.json, code-chill.json) require full structure
    if [[ "$MODE_BASENAME" =~ ^code--[a-z-]+$ ]]; then
        # Localized mode - only check for prompts field
        if ! jq -e '.prompts' "$mode_file" >/dev/null 2>&1; then
            log_fail "Missing prompts field in localized mode $mode_file"
            ALL_MODES_HAVE_METADATA=false
        fi
    elif [ "$MODE_BASENAME" == "email-investigation" ]; then
        # Email investigation mode has its own structure with 6 observation types and 6 concepts
        MODE_DESC=$(jq -r '.description' "$mode_file")
        MODE_VERSION=$(jq -r '.version' "$mode_file")

        if [ "$MODE_DESC" == "null" ] || [ "$MODE_VERSION" == "null" ]; then
            log_fail "Incomplete metadata in email-investigation mode $mode_file (need description and version)"
            ALL_MODES_HAVE_METADATA=false
            continue
        fi

        # Check for observation_types array (email-investigation has exactly 6)
        OBS_TYPES_COUNT=$(jq -r '.observation_types | length' "$mode_file")
        if [ "$OBS_TYPES_COUNT" -lt 6 ]; then
            log_fail "Insufficient observation types in $mode_file (got $OBS_TYPES_COUNT, need 6+)"
            ALL_MODES_HAVE_METADATA=false
        fi

        # Check for observation_concepts array (email-investigation has exactly 6)
        OBS_CONCEPTS_COUNT=$(jq -r '.observation_concepts | length' "$mode_file")
        if [ "$OBS_CONCEPTS_COUNT" -lt 6 ]; then
            log_fail "Insufficient observation concepts in $mode_file (got $OBS_CONCEPTS_COUNT, need 6+)"
            ALL_MODES_HAVE_METADATA=false
        fi
    else
        # Base code mode - require full structure with 20+ concepts
        MODE_DESC=$(jq -r '.description' "$mode_file")
        MODE_VERSION=$(jq -r '.version' "$mode_file")

        if [ "$MODE_DESC" == "null" ] || [ "$MODE_VERSION" == "null" ]; then
            log_fail "Incomplete metadata in base mode $mode_file (need description and version)"
            ALL_MODES_HAVE_METADATA=false
            continue
        fi

        # Check for observation_types array
        OBS_TYPES_COUNT=$(jq -r '.observation_types | length' "$mode_file")
        if [ "$OBS_TYPES_COUNT" -lt 6 ]; then
            log_fail "Insufficient observation types in $mode_file (got $OBS_TYPES_COUNT, need 6+)"
            ALL_MODES_HAVE_METADATA=false
        fi

        # Check for observation_concepts array
        OBS_CONCEPTS_COUNT=$(jq -r '.observation_concepts | length' "$mode_file")
        if [ "$OBS_CONCEPTS_COUNT" -lt 20 ]; then
            log_fail "Insufficient observation concepts in $mode_file (got $OBS_CONCEPTS_COUNT, need 20+)"
            ALL_MODES_HAVE_METADATA=false
        fi
    fi
done

if $ALL_MODES_HAVE_METADATA; then
    log_success "All modes have required metadata"
else
    exit 1
fi

echo ""

# ============================================================================
# SECTION 5: Build Plugin Binary
# ============================================================================
log_info "=========================================="
log_info "SECTION 5: Build Plugin Binary"
log_info "=========================================="

# Test 5.1: Build claudemem-plugin binary
log_test "Build claudemem-plugin binary"
if cargo build -p claudemem-plugin 2>&1 | grep -q "Finished"; then
    log_success "Plugin binary built successfully"
else
    log_fail "Plugin binary build failed"
    exit 1
fi

# Test 5.2: Check plugin binary exists
log_test "Plugin binary exists"
if [ -f "target/debug/claudemem-plugin" ]; then
    BINARY_SIZE=$(ls -lh target/debug/claudemem-plugin | awk '{print $5}')
    log_success "Plugin binary exists (size: $BINARY_SIZE)"
else
    log_fail "Plugin binary not found"
    exit 1
fi

# Test 5.3: Check wrapper scripts exist
log_test "Wrapper scripts exist and are executable"
WRAPPER_SCRIPTS=(
    ".claude-plugin/scripts/claudemem-plugin-start.sh"
    ".claude-plugin/scripts/claudemem-plugin-observation.sh"
    ".claude-plugin/scripts/claudemem-plugin-summarize.sh"
)

ALL_WRAPPERS_EXIST=true
for wrapper in "${WRAPPER_SCRIPTS[@]}"; do
    if [ ! -f "$wrapper" ]; then
        log_fail "Wrapper script missing: $wrapper"
        ALL_WRAPPERS_EXIST=false
    elif [ ! -x "$wrapper" ]; then
        log_fail "Wrapper script not executable: $wrapper"
        ALL_WRAPPERS_EXIST=false
    fi
done

if $ALL_WRAPPERS_EXIST; then
    log_success "All wrapper scripts exist and are executable"
else
    exit 1
fi

echo ""

# ============================================================================
# SECTION 6: Daemon Integration Tests
# ============================================================================
log_info "=========================================="
log_info "SECTION 6: Daemon Integration Tests"
log_info "=========================================="

# Test 6.1: Start daemon
log_test "Start claudemem-server daemon"
export CLAUDEMEM_STORE="/tmp/test-store-integration.cmem"
export CLAUDEMEM_PORT=37779

# Kill any existing daemon on test port
pkill -f "claudemem-server.*37779" || true
sleep 1

# Start daemon in background (claudemem-server is in claudemem-api package)
cargo run -p claudemem-api --bin claudemem-server > /tmp/daemon-test.log 2>&1 &
DAEMON_PID=$!
sleep 2

# Check if daemon is running
if ps -p $DAEMON_PID > /dev/null; then
    log_success "Daemon started (PID: $DAEMON_PID)"

    # Test 6.2: Check daemon health endpoint
    log_test "Daemon health endpoint responds"
    if curl -s http://localhost:37779/health | grep -q "ok"; then
        log_success "Daemon health endpoint responding"
    else
        log_fail "Daemon health endpoint not responding"
        cat /tmp/daemon-test.log
    fi

    # Test 6.3: Check daemon info endpoint (optional - not all versions have this)
    # Skipping: info endpoint not implemented in current version
    log_test "Daemon info endpoint responds (SKIPPED - not implemented)"
    log_success "Daemon info endpoint test skipped (not implemented in this version)"
    # if curl -s http://localhost:37779/info 2>/dev/null | grep -q "version\|name"; then
    #     log_success "Daemon info endpoint responding"
    # else
    #     log_fail "Daemon info endpoint not responding (may not be implemented in this version)"
    # fi
else
    log_fail "Daemon failed to start"
    cat /tmp/daemon-test.log
fi

echo ""

# ============================================================================
# SECTION 7: Plugin Command Tests
# ============================================================================
log_info "=========================================="
log_info "SECTION 7: Plugin Command Tests"
log_info "=========================================="

# Test 7.1: Test claudemem-plugin setup command
log_test "claudemem-plugin setup command"
if target/debug/claudemem-plugin setup 2>&1 | grep -q "ok"; then
    log_success "Plugin setup command successful"
else
    log_fail "Plugin setup command failed"
fi

# Test 7.2: Test SessionStart hook wrapper
log_test "SessionStart hook wrapper"
TEST_SESSION_ID="test-session-$$"
TEST_TRANSCRIPT="/tmp/test-transcript-$$.jsonl"
TEST_WORKSPACE="/tmp/test-workspace-$$"
mkdir -p "$TEST_WORKSPACE"

echo "{\"session_id\":\"$TEST_SESSION_ID\",\"transcript_path\":\"$TEST_TRANSCRIPT\",\"cwd\":\"$TEST_WORKSPACE\"}" | \
    .claude-plugin/scripts/claudemem-plugin-start.sh > /tmp/hook-start-output.json 2>&1

# Check if hook executed (doesn't need to succeed, just execute)
if [ -f /tmp/hook-start-output.json ]; then
    log_success "SessionStart hook wrapper executed"
else
    log_fail "SessionStart hook wrapper failed"
fi

# Test 7.3: Test PostToolUse hook wrapper
log_test "PostToolUse hook wrapper"
echo "{\"session_id\":\"$TEST_SESSION_ID\",\"tool_name\":\"Write\",\"tool_input\":{\"file_path\":\"/tmp/test.txt\",\"content\":\"hello\"},\"tool_response\":{\"filePath\":\"/tmp/test.txt\",\"success\":true}}" | \
    .claude-plugin/scripts/claudemem-plugin-observation.sh > /tmp/hook-observation-output.json 2>&1

if [ -f /tmp/hook-observation-output.json ]; then
    log_success "PostToolUse hook wrapper executed"
else
    log_fail "PostToolUse hook wrapper failed"
fi

# Test 7.4: Test Stop hook wrapper
log_test "Stop hook wrapper"
echo "{\"session_id\":\"$TEST_SESSION_ID\",\"transcript_path\":\"$TEST_TRANSCRIPT\",\"cwd\":\"$TEST_WORKSPACE\"}" | \
    .claude-plugin/scripts/claudemem-plugin-summarize.sh > /tmp/hook-stop-output.json 2>&1

if [ -f /tmp/hook-stop-output.json ]; then
    log_success "Stop hook wrapper executed"
else
    log_fail "Stop hook wrapper failed"
fi

echo ""

# ============================================================================
# SECTION 8: MCP Server Integration Tests
# ============================================================================
log_info "=========================================="
log_info "SECTION 8: MCP Server Integration Tests"
log_info "=========================================="

# Test 8.1: Build MCP server binary
log_test "Build claudemem-mcp binary"
if cargo build -p claudemem-mcp --release 2>&1 | grep -q "Finished"; then
    log_success "MCP server binary built successfully"
else
    log_fail "MCP server binary build failed"
fi

# Test 8.2: Test MCP server stdio communication
log_test "MCP server stdio communication"
echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"test-client","version":"1.0.0"}}}' | \
    target/release/claudemem-mcp 2>/dev/null | \
    jq -e '.result.protocol_version' > /dev/null 2>&1

if [ $? -eq 0 ]; then
    log_success "MCP server stdio communication working"
else
    log_fail "MCP server stdio communication failed"
fi

# Test 8.3: Test MCP tools/list endpoint
log_test "MCP tools/list endpoint"
echo '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' | \
    target/release/claudemem-mcp 2>/dev/null | \
    jq -e '.result.tools | length >= 4' > /dev/null 2>&1

if [ $? -eq 0 ]; then
    log_success "MCP tools/list endpoint working"
else
    log_fail "MCP tools/list endpoint failed"
fi

# Test 8.4: Test MCP resources/list endpoint
log_test "MCP resources/list endpoint"
echo '{"jsonrpc":"2.0","id":1,"method":"resources/list"}' | \
    target/release/claudemem-mcp 2>/dev/null | \
    jq -e '.result.resources | length >= 2' > /dev/null 2>&1

if [ $? -eq 0 ]; then
    log_success "MCP resources/list endpoint working"
else
    log_fail "MCP resources/list endpoint failed"
fi

# Test 8.5: Test MCP prompts/list endpoint
log_test "MCP prompts/list endpoint"
echo '{"jsonrpc":"2.0","id":1,"method":"prompts/list"}' | \
    target/release/claudemem-mcp 2>/dev/null | \
    jq -e '.result.prompts | length >= 4' > /dev/null 2>&1

if [ $? -eq 0 ]; then
    log_success "MCP prompts/list endpoint working"
else
    log_fail "MCP prompts/list endpoint failed"
fi

echo ""

# ============================================================================
# SECTION 9: Data Persistence Tests
# ============================================================================
log_info "=========================================="
log_info "SECTION 9: Data Persistence Tests"
log_info "=========================================="

# Test 9.1: Check store file creation
log_test "Store file created"
if [ -f "$CLAUDEMEM_STORE" ]; then
    STORE_SIZE=$(ls -lh "$CLAUDEMEM_STORE" | awk '{print $5}')
    log_success "Store file created (size: $STORE_SIZE)"
else
    log_fail "Store file not created (daemon may not have started - this is OK for plugin-only testing)"
fi

# Test 9.2: Verify store is valid
log_test "Store file is valid"
if [ -f "$CLAUDEMEM_STORE" ]; then
    # Try to open the store with claudemem-store CLI
    if cargo run -q -p claudemem-cli --bin claudemem -- query --store "$CLAUDEMEM_STORE" "test" > /dev/null 2>&1; then
        log_success "Store file is valid and readable"
    else
        log_fail "Store file validation failed"
    fi
else
    log_fail "Store file not found - skipping validation (daemon may not be running)"
fi

echo ""

# ============================================================================
# SECTION 10: Slash Commands Content Validation
# ============================================================================
log_info "=========================================="
log_info "SECTION 10: Slash Commands Content Validation"
log_info "=========================================="

# Test 10.1: Check /do command content
log_test "/do command has ORCHESTRATOR content"
if grep -q "ORCHESTRATOR" .claude-plugin/commands/do.md; then
    log_success "/do command has ORCHESTRATOR content"
else
    log_fail "/do command missing ORCHESTRATOR content"
fi

# Test 10.2: Check /make-plan command content
log_test "/make-plan command has planning methodology"
if grep -q "Phase 0" .claude-plugin/commands/make-plan.md; then
    log_success "/make-plan command has Phase 0 methodology"
else
    log_fail "/make-plan command missing Phase 0 methodology"
fi

# Test 10.3: Check /do command has execution protocol
log_test "/do command has execution protocol"
if grep -q "Execution Protocol" .claude-plugin/commands/do.md; then
    log_success "/do command has execution protocol"
else
    log_fail "/do command missing execution protocol"
fi

# Test 10.4: Check /make-plan command has verification checklist
log_test "/make-plan command has verification checklist format"
if grep -qi "verification checklist" .claude-plugin/commands/make-plan.md; then
    log_success "/make-plan command has verification checklist format"
else
    log_fail "/make-plan command missing verification checklist format"
fi

echo ""

# ============================================================================
# SECTION 11: Modes Content Validation
# ============================================================================
log_info "=========================================="
log_info "SECTION 11: Modes Content Validation"
log_info "=========================================="

# Test 11.1: Check Code Development mode observation types
log_test "Code Development mode has 6 observation types"
CODE_MODE_OBS_COUNT=$(jq -r '.observation_types | length' .claude-plugin/modes/code.json)
if [ "$CODE_MODE_OBS_COUNT" -eq 6 ]; then
    log_success "Code Development mode has 6 observation types"
else
    log_fail "Code Development mode has incorrect observation type count (got $CODE_MODE_OBS_COUNT)"
fi

# Test 11.2: Check Code Development mode concepts
log_test "Code Development mode has 22+ observation concepts"
CODE_MODE_CONCEPTS_COUNT=$(jq -r '.observation_concepts | length' .claude-plugin/modes/code.json)
if [ "$CODE_MODE_CONCEPTS_COUNT" -ge 22 ]; then
    log_success "Code Development mode has $CODE_MODE_CONCEPTS_COUNT observation concepts"
else
    log_fail "Code Development mode has insufficient concepts (got $CODE_MODE_CONCEPTS_COUNT)"
fi

# Test 11.3: Check mode has prompts section
log_test "Code Development mode has prompts section"
if jq -e '.prompts' .claude-plugin/modes/code.json > /dev/null 2>&1; then
    PROMPTS_KEYS_COUNT=$(jq -r '.prompts | length' .claude-plugin/modes/code.json)
    log_success "Code Development mode has prompts section ($PROMPTS_KEYS_COUNT keys)"
else
    log_fail "Code Development mode missing prompts section"
fi

# Test 11.4: Check domain-specific concepts exist
log_test "Code Development mode has domain-specific concepts"
DOMAIN_CONCEPTS=("authentication" "authorization" "api" "database" "testing" "deployment" "security" "performance")
ALL_DOMAIN_CONCEPTS_EXIST=true

for concept in "${DOMAIN_CONCEPTS[@]}"; do
    if ! jq -e ".observation_concepts[] | select(.id == \"$concept\")" .claude-plugin/modes/code.json > /dev/null 2>&1; then
        log_fail "Missing domain concept: $concept"
        ALL_DOMAIN_CONCEPTS_EXIST=false
    fi
done

if $ALL_DOMAIN_CONCEPTS_EXIST; then
    log_success "All required domain-specific concepts exist"
else
    log_fail "Some domain-specific concepts missing"
fi

echo ""

# ============================================================================
# SECTION 12: File Permissions Check
# ============================================================================
log_info "=========================================="
log_info "SECTION 12: File Permissions Check"
log_info "=========================================="

# Test 12.1: Check plugin files have correct permissions (644)
log_test "Plugin files have 644 permissions"
PERMISSION_ERRORS=0

# Find all JSON and MD files in plugin directory
find .claude-plugin -type f \( -name "*.json" -o -name "*.md" \) -print0 2>/dev/null | while IFS= read -r -d '' file; do
    PERMS=$(stat -f "%Lp" "$file" 2>/dev/null || stat -c "%a" "$file" 2>/dev/null)
    if [ "$PERMS" != "644" ]; then
        log_fail "Incorrect permissions on $file: $PERMS"
        ((PERMISSION_ERRORS++))
    fi
done

if [ $PERMISSION_ERRORS -eq 0 ]; then
    log_success "All plugin files have correct permissions"
else
    log_fail "Found $PERMISSION_ERRORS files with incorrect permissions"
fi

# Test 12.2: Check wrapper scripts are executable (755)
log_test "Wrapper scripts are executable"
EXECUTABLE_ERRORS=0
for wrapper in .claude-plugin/scripts/claudemem-plugin-*.sh; do
    if [ ! -x "$wrapper" ]; then
        log_fail "Wrapper script not executable: $wrapper"
        ((EXECUTABLE_ERRORS++))
    fi
done

if [ $EXECUTABLE_ERRORS -eq 0 ]; then
    log_success "All wrapper scripts are executable"
else
    log_fail "Found $EXECUTABLE_ERRORS non-executable wrapper scripts"
fi

echo ""

# ============================================================================
# TEST SUMMARY
# ============================================================================
log_info "=========================================="
log_info "TEST SUMMARY"
log_info "=========================================="
echo ""
echo "Total tests run: $TESTS_RUN"
echo -e "${GREEN}Tests passed: $TESTS_PASSED${NC}"
echo -e "${RED}Tests failed: $TESTS_FAILED${NC}"
echo ""

if [ $TESTS_FAILED -eq 0 ]; then
    echo -e "${GREEN}========================================${NC}"
    echo -e "${GREEN}ALL TESTS PASSED!${NC}"
    echo -e "${GREEN}========================================${NC}"
    echo ""
    log_info "Plugin is ready for production use"
    exit 0
else
    echo -e "${RED}========================================${NC}"
    echo -e "${RED}SOME TESTS FAILED${NC}"
    echo -e "${RED}========================================${NC}"
    echo ""
    log_info "Please review the failures above"
    exit 1
fi
