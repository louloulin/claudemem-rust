#!/usr/bin/env bash
#
# ClaudeMem Rust Plugin Setup Hook
# Initializes storage and daemon for Rust claudemem plugin
#

set -euo pipefail

# Use CLAUDE_PLUGIN_ROOT if available, otherwise detect from script location
if [[ -z "${CLAUDE_PLUGIN_ROOT:-}" ]]; then
  SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
  ROOT="$(dirname "$SCRIPT_DIR")"
else
  ROOT="$CLAUDE_PLUGIN_ROOT"
fi

# Configuration
CONFIG_DIR="$HOME/.claude-mem"
STORE_FILE="$CONFIG_DIR/store.cmem"
LOG_FILE="$CONFIG_DIR/error.log"
DAEMON_PORT=37778

# Colors (when terminal supports it)
if [[ -t 2 ]]; then
  RED='\033[0;31m'
  GREEN='\033[0;32m'
  YELLOW='\033[0;33m'
  BLUE='\033[0;34m'
  NC='\033[0m' # No Color
else
  RED='' GREEN='' YELLOW='' BLUE='' NC=''
fi

log_info()  { echo -e "${BLUE}ℹ${NC} $*" >&2; }
log_ok()    { echo -e "${GREEN}✓${NC} $*" >&2; }
log_warn()  { echo -e "${YELLOW}⚠${NC} $*" >&2; }
log_error() { echo -e "${RED}✗${NC} $*" >&2; }

#
# Detect claudemem-plugin binary location
#
find_claudemem_plugin() {
  # Check plugin bin/ directory first (prebuilt installation)
  if [[ -x "$ROOT/bin/claudemem-plugin" ]]; then
    echo "$ROOT/bin/claudemem-plugin"
    return 0
  fi

  # Check PATH (source installation)
  if command -v claudemem-plugin &>/dev/null; then
    echo "claudemem-plugin"
    return 0
  fi

  return 1
}

#
# Platform detection
#
detect_platform() {
  local os=$(uname -s)
  local arch=$(uname -m)

  case "$os-$arch" in
    Darwin-arm64) echo "darwin-aarch64" ;;
    Darwin-x86_64) echo "darwin-x86_64" ;;
    Linux-x86_64) echo "linux-x86_64" ;;
    Linux-aarch64) echo "linux-aarch64" ;;
    Linux-armv7l) echo "linux-armv7" ;;
    *)
      echo "unknown"
      return 1
      ;;
  esac
}

#
# Main setup
#

log_info "ClaudeMem Rust Plugin Setup"
log_info "============================"

# 1. Detect platform
PLATFORM=$(detect_platform)
log_ok "Platform: $PLATFORM"

# 2. Find claudemem-plugin binary
CLAUDEMEM_PLUGIN=$(find_claudemem_plugin)
if [[ -z "$CLAUDEMEM_PLUGIN" ]]; then
  log_error "ClaudeMem plugin binary not found!"
  echo "" >&2
  echo "❌ ClaudeMem插件未正确安装" >&2
  echo "" >&2
  echo "缺少二进制文件。请选择以下安装方式之一：" >&2
  echo "" >&2
  echo "📦 预编译安装（推荐）:" >&2
  echo "  1. 下载对应平台的预编译包" >&2
  echo "  2. 解压到 ~/.claude/plugins/claudemem-rust/" >&2
  echo "" >&2
  echo "🔨 源码安装:" >&2
  echo "  1. git clone https://github.com/xxx/claudemem-rust.git" >&2
  echo "  2. cd claudemem-rust" >&2
  echo "  3. cargo build --release" >&2
  echo "  4. export PATH=\"\$PATH:\$PWD/target/release\"" >&2
  echo "" >&2
  echo "详细信息: https://github.com/xxx/claudemem-rust#installation" >&2
  exit 1
fi

log_ok "Binary found: $CLAUDEMEM_PLUGIN"

# 3. Create config directory
if [[ ! -d "$CONFIG_DIR" ]]; then
  log_info "Creating config directory: $CONFIG_DIR"
  if ! mkdir -p "$CONFIG_DIR" 2>/dev/null; then
    log_error "Permission denied"
    echo "" >&2
    echo "❌ 权限不足" >&2
    echo "" >&2
    echo "无法创建配置目录: $CONFIG_DIR" >&2
    echo "" >&2
    echo "修复方法:" >&2
    echo "  mkdir -p $CONFIG_DIR" >&2
    echo "  chmod 755 $CONFIG_DIR" >&2
    echo "" >&2
    echo "然后重新启动Claude Code。" >&2
    exit 1
  fi
  log_ok "Config directory created"
else
  log_ok "Config directory exists"
fi

# 4. Initialize storage (if needed)
if [[ ! -f "$STORE_FILE" ]]; then
  log_info "Initializing storage: $STORE_FILE"
  if ! "$CLAUDEMEM_PLUGIN" setup 2>>"$LOG_FILE"; then
    log_error "Failed to initialize storage"
    echo "Check log: $LOG_FILE" >&2
    exit 1
  fi
  log_ok "Storage initialized"
else
  log_ok "Storage exists"
fi

# 5. Check daemon status
DAEMON_PID=""
if command -v lsof &>/dev/null; then
  DAEMON_PID=$(lsof -ti:$DAEMON_PORT 2>/dev/null || true)
elif command -v netstat &>/dev/null; then
  DAEMON_PID=$(netstat -an 2>/dev/null | grep ":$DAEMON_PORT " | grep LISTEN | awk '{print $4}' || true)
fi

if [[ -n "$DAEMON_PID" ]]; then
  log_ok "Daemon running (PID: $DAEMON_PID)"
else
  log_warn "Daemon not running on port $DAEMON_PORT"
  log_info "Start daemon with: claudemem-daemon start"
fi

# 6. Version marker
echo "{\"version\":\"0.1.0\",\"platform\":\"$PLATFORM\",\"installedAt\":\"$(date -u +%Y-%m-%dT%H:%M:%SZ)\"}" > "$ROOT/.install-version"

log_ok ""
log_ok "✅ ClaudeMem Rust插件已就绪 (v0.1.0)"
log_ok ""
log_ok "配置目录: $CONFIG_DIR"
log_ok "存储文件: $STORE_FILE"
log_ok "日志文件: $LOG_FILE"

exit 0
