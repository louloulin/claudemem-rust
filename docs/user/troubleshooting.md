# Troubleshooting Guide

Solutions to common problems when using Claude-Mem Rust.

## Table of Contents

- [Installation Issues](#installation-issues)
- [Build Issues](#build-issues)
- [Runtime Issues](#runtime-issues)
- [Performance Issues](#performance-issues)
- [Storage Issues](#storage-issues)
- [Search Issues](#search-issues)
- [FFI Integration Issues](#ffi-integration-issues)
- [Getting Help](#getting-help)

## Installation Issues

### Problem: Rust Not Found

**Error:**
```
bash: rustc: command not found
```

**Solution:**
Install Rust using rustup:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

Verify installation:
```bash
rustc --version
cargo --version
```

### Problem: Wrong Rust Version

**Error:**
```
error: package `claudemem-core v0.1.0` is not compatible with Rust 1.70
```

**Solution:**
Update Rust to 1.75 or later:

```bash
rustup update stable
rustup default stable
```

### Problem: Git Not Found

**Error:**
```
fatal: 'git' is not recognized as an internal or external command
```

**Solution:**

**macOS:**
```bash
xcode-select --install
```

**Ubuntu/Debian:**
```bash
sudo apt-get install git
```

**Windows:**
Download from [git-scm.com](https://git-scm.com/download/win)

### Problem: Permission Denied

**Error:**
```
Permission denied (publickey)
fatal: Could not read from remote repository
```

**Solution:**
Configure SSH or use HTTPS:

```bash
# Use HTTPS instead of SSH
git clone https://github.com/anthropics/claude-mem-rust.git
```

## Build Issues

### Problem: Build Fails with Dependency Error

**Error:**
```
error: failed to select a version for `tantivy`.
```

**Solution:**
Update dependencies and clean build:

```bash
cargo update
cargo clean
cargo build --workspace
```

### Problem: Out of Memory During Build

**Error:**
```
error: could not compile `claudemem-store` (Out of memory)
```

**Solution:**
Limit parallel jobs:

```bash
# Limit to 2 jobs
cargo build --workspace -j 2

# Or set environment variable
export CARGO_BUILD_JOBS=2
cargo build --workspace
```

### Problem: Linker Errors on macOS

**Error:**
```
error: linking with `cc` failed: exit code: 1
Undefined symbols for architecture x86_64:
  "_sec_copy_duplicate_certificate"
```

**Solution:**
Install Xcode Command Line Tools:

```bash
xcode-select --install
sudo xcode-select -s /Library/Developer/CommandLineTools
```

### Problem: Build Too Slow

**Symptom:**
First build takes more than 10 minutes.

**Solutions:**

1. **Use cargo-chef** (for cached builds):
```bash
cargo install cargo-chef
```

2. **Use sccache** (for shared cache):
```bash
cargo install sccache
export RUSTC_WRAPPER=sccache
```

3. **Build only what you need:**
```bash
# Build specific crate
cargo build -p claudemem-cli

# Skip doc generation
cargo build --workspace --no-deps
```

### Problem: Rustdoc Warnings

**Error:**
```
warning: unclosed HTML tag `f32`
```

**Solution:**
Fix doc comments or use backticks:

```rust
/// Before: Vec<f32>
/// After: `Vec<f32>`
```

Or suppress warnings:
```bash
cargo doc --no-deps --workspace 2>&1 | grep -v "warning:"
```

## Runtime Issues

### Problem: Store File Not Found

**Error:**
```
Error: Store file not found: my-memories.cmem
```

**Solution:**
Create the store first:

```bash
cargo run -p claudemem-cli -- create my-memories.cmem
```

Or specify full path:
```bash
cargo run -p claudemem-cli -- put /full/path/to/my-memories.cmem \
  --type tool_use --content "Test"
```

### Problem: Permission Denied Writing to Store

**Error:**
```
Error: Permission denied: ./my-memories.cmem
```

**Solution:**
Check file permissions:

```bash
ls -la my-memories.cmem

# Fix permissions
chmod 644 my-memories.cmem
```

Or run with appropriate user:
```bash
# Don't use sudo unless necessary
# Instead, fix directory ownership
sudo chown $USER:$USER my-memories.cmem
```

### Problem: Store File Corrupted

**Error:**
```
Error: Invalid checksum in header
```

**Solution:**
Restore from backup:

```bash
# If you have a backup
cp my-memories.cmem.backup my-memories.cmem

# Try recovery mode
cargo run -p claudemem-cli -- recover my-memories.cmem
```

### Problem: WAL Replay Failed

**Error:**
```
Error: WAL replay failed: checksum mismatch
```

**Solution:**
Force checkpoint (may lose recent data):

```bash
cargo run -p claudemem-cli -- checkpoint --force my-memories.cmem
```

## Performance Issues

### Problem: Slow Search (>200ms)

**Symptom:**
Search takes more than 200ms.

**Solutions:**

1. **Reduce HNSW ef_search:**
```toml
[search.hnsw]
ef_search = 32  # Default is 50
```

2. **Disable vector search (temporarily):**
```toml
[search]
hybrid_alpha = 0.0  # Lexical only
```

3. **Rebuild index:**
```bash
cargo run -p claudemem-cli -- rebuild-index my-memories.cmem
```

### Problem: High Memory Usage (>100MB)

**Symptom:**
Process using more than 100MB RAM.

**Solutions:**

1. **Reduce cache sizes:**
```toml
[performance]
index_memory_mb = 128
vector_cache_mb = 64
observation_cache_mb = 32
```

2. **Disable mmap:**
```toml
[performance]
mmap_enabled = false
```

3. **Checkpoint more frequently:**
```toml
[store]
checkpoint_interval_sec = 60
```

### Problem: Slow Writes

**Symptom:**
Each write takes more than 10ms.

**Solutions:**

1. **Lower compression level:**
```toml
[store]
compression_level = 1  # Fast compression
```

2. **Reduce WAL size:**
```toml
[store]
wal_size_mb = 16
```

3. **Use batch sync:**
```toml
[performance]
sync_strategy = "batch"
sync_interval_ms = 100
```

## Storage Issues

### Problem: Disk Space Running Out

**Symptom:**
.cmem file growing too large.

**Solutions:**

1. **Increase compression:**
```toml
[store]
compression_level = 9  # Better compression
```

2. **Generate summaries (compress old data):**
```bash
cargo run -p claudemem-cli -- summarize my-memories.cmem --compress-old
```

3. **Export and rebuild:**
```bash
# Export all data
cargo run -p claudemem-cli -- export my-memories.cmem \
  --format json \
  --output backup.json

# Create new store
cargo run -p claudemem-cli -- create my-memories-new.cmem

# Import data
cargo run -p claudemem-cli -- import my-memories-new.cmem backup.json
```

### Problem: Too Many Files

**Symptom:**
Directory cluttered with temporary files.

**Solution:**
Clean build artifacts:

```bash
cargo clean

# Or clean manually
rm -rf target/
rm -rf .ralph/tmp/
```

### Problem: WAL Too Large

**Symptom:**
WAL exceeds configured size.

**Solution:**
Force checkpoint:

```bash
cargo run -p claudemem-cli -- checkpoint my-memories.cmem
```

## Search Issues

### Problem: No Results Found

**Symptom:**
Search returns 0 results when data exists.

**Solutions:**

1. **Check query terms:**
```bash
# Try broader terms
cargo run -p claudemem-cli -- search my-memories.cmem "rust"  # Instead of "rust tokio async"

# Try exact phrase
cargo run -p claudemem-cli -- search my-memories.cmem '"exact phrase"'
```

2. **Adjust hybrid_alpha:**
```toml
[search]
# Favor semantic search
hybrid_alpha = 0.7

# Or favor exact match
hybrid_alpha = 0.3
```

3. **Rebuild index:**
```bash
cargo run -p claudemem-cli -- rebuild-index my-memories.cmem
```

### Problem: Poor Result Relevance

**Symptom:**
Results don't match what you expected.

**Solutions:**

1. **Check tags:**
```bash
cargo run -p claudemem-cli -- search my-memories.cmem "query" --tags relevant-tag
```

2. **Use boolean operators:**
```bash
cargo run -p claudemem-cli -- search my-memories.cmem "rust AND tokio"
cargo run -p claudemem-cli -- search my-memories.cmem "auth OR authentication"
```

3. **Increase top_k:**
```bash
cargo run -p claudemem-cli -- search my-memories.cmem "query" --top-k 20
```

### Problem: Search Inconsistent

**Symptom:**
Same query returns different results each time.

**Solution:**
Check for concurrent writes:

```bash
# Pause writes and retry
# Or increase query cache:
[search]
tantivy_search_cache_num_docs = 10000
```

## FFI Integration Issues

### Problem: napi-rs Build Fails

**Error:**
```
Error: napi build failed
```

**Solution:**
Install Node.js dependencies:

```bash
cd claudemem-ffi
npm install
npm run build
```

### Problem: FFI Function Not Found

**Error (Node.js):**
```
TypeError: claudemem.storeObservation is not a function
```

**Solution:**
Check FFI bindings:

```typescript
// Make sure you're importing correctly
import { storeObservation } from '@claudemem/rust';

// Or
const claudemem = require('@claudemem/rust');
claudemem.storeObservation(...);
```

### Problem: Type Errors in TypeScript

**Error:**
```
TS2345: Argument of type 'string' is not assignable to parameter of type 'Observation'
```

**Solution:**
Check type definitions:

```bash
# Regenerate types
cd claudemem-ffi
npm run build:dts
```

## API Issues

### Problem: API Server Not Starting

**Error:**
```
Error: Failed to bind to 127.0.0.1:37777
```

**Solution:**
Check if port is in use:

```bash
# macOS/Linux
lsof -i :37777

# Kill existing process
kill -9 <PID>

# Or use different port
cargo run -p claudemem-api -- --port 40000
```

### Problem: CORS Errors

**Error (Browser):**
```
Access to fetch at 'http://127.0.0.1:37777' has been blocked by CORS policy
```

**Solution:**
Configure CORS:

```toml
[api]
cors_enabled = true
cors_origins = ["http://localhost:3000", "https://yourdomain.com"]
```

Or from command line:
```bash
cargo run -p claudemem-api -- \
  --cors-enabled \
  --cors-origins "http://localhost:3000"
```

## Debug Mode

Enable verbose logging for debugging:

```bash
# Set log level
export CLAUDEMEM_LOG_LEVEL=debug
export CLAUDEMEM_LOG_FORMAT=pretty

# Run with debug output
cargo run -p claudemem-cli -- search my-memories.cmem "query"
```

## Getting Help

### Check Logs

```bash
# View logs
tail -f /var/log/claudemem/app.log

# Or if using file logging
cat ~/.local/share/claudemem/logs/app.log
```

### Run Diagnostics

```bash
cargo run -p claudemem-cli -- diagnostics my-memories.cmem
```

**Output:**
```
✓ Store: OK
✓ WAL: OK
✓ Lex Index: OK
⚠ Vec Index: Degraded (recall: 82%)
✓ Time Index: OK

Recommendation: Rebuild vector index
```

### Report a Bug

1. **Gather information:**
   ```bash
   cargo run -p claudemem-cli -- --version
   rustc --version
   uname -a  # macOS/Linux
   systeminfo  # Windows
   ```

2. **Create minimal reproducible example**

3. **File an issue:**
   - GitHub: https://github.com/anthropics/claude-mem-rust/issues
   - Include: Error message, steps to reproduce, system info

### Community Support

- **GitHub Discussions:** https://github.com/anthropics/claude-mem-rust/discussions
- **Discord:** (link when available)
- **Documentation:** https://docs.claudemem-rust.com

## Common Error Messages

| Error | Cause | Solution |
|-------|-------|----------|
| `Store file not found` | File doesn't exist | Create store with `create` command |
| `Permission denied` | Insufficient permissions | Check file/directory permissions |
| `Invalid checksum` | File corruption | Restore from backup |
| `WAL replay failed` | WAL corruption | Force checkpoint |
| `Port already in use` | API port conflict | Kill process or change port |
| `CORS policy blocked` | CORS misconfigured | Configure CORS origins |
| `Index not found` | Missing index | Rebuild index |
| `Out of memory` | Memory limit reached | Reduce cache sizes |

## Prevention Tips

1. **Regular backups:**
   ```bash
   cp my-memories.cmem my-memories.cmem.backup.$(date +%Y%m%d)
   ```

2. **Monitor disk space:**
   ```bash
   df -h  # Check available space
   du -h my-memories.cmem  # Check store size
   ```

3. **Regular checkpoints:**
   ```bash
   cargo run -p claudemem-cli -- checkpoint my-memories.cmem
   ```

4. **Keep dependencies updated:**
   ```bash
   cargo update
   ```

5. **Run diagnostics regularly:**
   ```bash
   cargo run -p claudemem-cli -- diagnostics my-memories.cmem
   ```

## Next Steps

- [Installation Guide](installation.md) - Installation help
- [Configuration Reference](configuration.md) - Configuration tuning
- [API Documentation](../developer/api.md) - API reference
