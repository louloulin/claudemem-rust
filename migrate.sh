#!/bin/bash
# Ralph Migration Launcher
#
# This script launches Ralph to orchestrate the claude-mem migration

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${GREEN}╔════════════════════════════════════════════════╗${NC}"
echo -e "${GREEN}║  Claude-Mem Rust Migration - Ralph Launcher  ║${NC}"
echo -e "${GREEN}╚════════════════════════════════════════════════╝${NC}"
echo ""

# Check if Ralph is installed
if ! command -v ralph &> /dev/null; then
    echo -e "${RED}Error: Ralph CLI is not installed${NC}"
    echo -e "${YELLOW}Install from: https://github.com/your-repo/ralph${NC}"
    exit 1
fi

# Check if we're in the right directory
if [ ! -f "claudemem-migration.yml" ]; then
    echo -e "${RED}Error: claudemem-migration.yml not found${NC}"
    echo -e "${YELLOW}Run this script from the claudemem-rust directory${NC}"
    exit 1
fi

# Parse arguments
PROMPT="Migrate claude-mem from TypeScript to Rust following the phased Ralph Hat approach. Start with Phase 1 (Planning and Analysis)."

# Special commands
case "${1:-}" in
  "plan")
    PROMPT="Create a detailed migration plan for claude-mem, analyzing the TypeScript codebase and identifying all components to migrate."
    ;;
  "infra")
    PROMPT="Set up the Rust project infrastructure with workspace structure, build configuration, and development tools."
    ;;
  "storage")
    PROMPT="Implement the Memvid-inspired storage layer with single-file format, WAL, and hybrid search capabilities."
    ;;
  "hats")
    PROMPT="Implement the Ralph-style Hat system with EventBus, HatRegistry, and the 5 core claude-mem hats."
    ;;
  "ffi")
    PROMPT="Build the Node.js ↔ Rust FFI bridge using napi-rs with zero-copy data transfer."
    ;;
  "api")
    PROMPT="Implement the HTTP API using Axum with all CRUD and search endpoints."
    ;;
  "migrate")
    PROMPT="Execute the data migration from SQLite to .cmem format with validation and rollback support."
    ;;
  "test")
    PROMPT="Run comprehensive testing including unit tests, integration tests, performance benchmarks, and compatibility validation."
    ;;
  "docs")
    PROMPT="Create comprehensive documentation including user guide, API docs, migration guide, and troubleshooting."
    ;;
  "release")
    PROMPT="Prepare and execute the release with all build artifacts, publishing, and announcements."
    ;;
  *)
    if [ -n "${1:-}" ]; then
      PROMPT="$1"
    fi
    ;;
esac

echo -e "${YELLOW}Starting Ralph with migration configuration...${NC}"
echo ""
echo -e "${YELLOW}Configuration:${NC} claudemem-migration.yml"
echo -e "${YELLOW}Prompt:${NC} $PROMPT"
echo ""
echo -e "${GREEN}─────────────────────────────────────────────${NC}"
echo ""

# Launch Ralph
ralph run -c claudemem-migration.yml -p "$PROMPT"

# Check exit code
if [ $? -eq 0 ]; then
    echo ""
    echo -e "${GREEN}─────────────────────────────────────────────${NC}"
    echo -e "${GREEN}✓ Migration task completed successfully!${NC}"
    echo -e "${GREEN}─────────────────────────────────────────────${NC}"
else
    echo ""
    echo -e "${RED}─────────────────────────────────────────────${NC}"
    echo -e "${RED}✗ Migration task failed${NC}"
    echo -e "${YELLOW}Check .ralph/diagnostics/ for details${NC}"
    echo -e "${RED}─────────────────────────────────────────────${NC}"
    exit 1
fi
