# Migration Guide

Migrating from TypeScript Claude-Mem to Rust implementation.

## Table of Contents

- [Overview](#overview)
- [Migration Prerequisites](#migration-prerequisites)
- [Migration Steps](#migration-steps)
- [Data Migration](#data-migration)
- [API Changes](#api-changes)
- [Rollback Procedure](#rollback-procedure)
- [Compatibility Notes](#compatibility-notes)

## Overview

This guide helps you migrate from the TypeScript version of Claude-Mem to the high-performance Rust implementation.

### Migration Benefits

| Aspect | TypeScript | Rust | Improvement |
|--------|-----------|------|-------------|
| Startup Time | ~2s | ~50ms | **40x faster** |
| Memory Usage | ~150MB | ~20MB | **7.5x less** |
| Throughput | ~500 ops/s | ~5000 ops/s | **10x more** |
| Search Latency | ~200ms | ~50ms | **4x faster** |

### Migration Scope

**What Migrates:**
- ✓ SQLite database → .cmem single-file format
- ✓ All observations, summaries, sessions
- ✓ Vector embeddings (regenerated)
- ✓ Hook script integration
- ✓ API endpoints

**What Doesn't Migrate:**
- ✗ Chroma sync (use Rust-native search)
- ✗ SSE broadcasting (use polling instead)
- ✗ Worker process architecture (hat system instead)

## Migration Prerequisites

### 1. Backup Existing Data

```bash
# Backup SQLite database
cp ~/claude-mem/data/claude-mem.db ~/claude-mem/data/claude-mem.db.backup

# Backup configuration
cp ~/claude-mem/config.json ~/claude-mem/config.json.backup

# Export data (optional, for safety)
cd ~/claude-mem
npm run export -- --format json --output ~/claude-mem-export.json
```

### 2. Install Rust Implementation

```bash
# Clone repository
git clone https://github.com/anthropics/claude-mem-rust.git
cd claude-mem-rust

# Build
cargo build --release --workspace

# Verify installation
cargo test --workspace
```

### 3. Stop TypeScript Version

```bash
# Stop Claude-Mem TypeScript
pm2 stop claude-mem
# or
systemctl --user stop claude-mem
```

## Migration Steps

### Step 1: Install Migration Tool

The migration tool is included in the CLI:

```bash
cargo install --path claudemem-cli
```

### Step 2: Create New Store

```bash
# Create .cmem store
claudemem-cli create ~/claude-mem-rust/data/project.cmem

# Verify creation
claudemem-cli info ~/claude-mem-rust/data/project.cmem
```

**Expected Output:**
```
Store: project.cmem
Created: 2026-02-06T10:00:00Z
Observations: 0
Summaries: 0
Sessions: 0
WAL: Enabled (64MB)
Indices: Ready
```

### Step 3: Run Migration

```bash
# Migrate from SQLite to .cmem
claudemem-cli migrate \
  --source ~/claude-mem/data/claude-mem.db \
  --destination ~/claude-mem-rust/data/project.cmem \
  --batch-size 1000
```

**Migration Progress:**
```
Migrating: 2026-02-06 10:00:00
[========================================>] 100%
Observations: 15234/15234 (100%)
Summaries: 342/342 (100%)
Sessions: 156/156 (100%)
Embeddings: 15234/15234 (100%)

✓ Migration complete in 2m 34s
✓ Validated: 15234 observations
⚠ Warnings: 3 (see migration.log)
✗ Errors: 0
```

### Step 4: Verify Migration

```bash
# Verify all data migrated
claudemem-cli info ~/claude-mem-rust/data/project.cmem

# Search for known data
claudemem-cli search ~/claude-mem-rust/data/project.cmem "known query"

# List observations
claudemem-cli list ~/claude-mem-rust/data/project.cmem | head -20
```

### Step 5: Update Hook Scripts

**Old Hook Script (TypeScript):**
```bash
#!/bin/bash
curl -X POST http://localhost:37777/observations \
  -H "Content-Type: application/json" \
  -d '{"type": "tool_use", "content": "..."}'
```

**New Hook Script (Rust):**
```bash
#!/bin/bash
claudemem-cli put ~/claude-mem-rust/data/project.cmem \
  --type tool_use \
  --content "..."
```

### Step 6: Start Rust API Server

```bash
# Start API server
claudemem-api --store ~/claude-mem-rust/data/project.cmem \
  --host 127.0.0.1 \
  --port 37777
```

### Step 7: Test Integration

```bash
# Test API endpoint
curl http://127.0.0.1:37777/health

# Test search
curl http://127.0.0.1:37777/search?q=test

# Test FFI
cd claudemem-ffi
npm test
```

## Data Migration

### Migration Process

The migration tool performs:

1. **Schema Analysis**
   - Reads SQLite schema
   - Maps to Rust types

2. **Batch Migration**
   - Migrates observations (batch size: 1000)
   - Migrates summaries
   - Migrates sessions
   - Regenerates embeddings

3. **Indexing**
   - Builds Tantivy index
   - Builds HNSW index
   - Builds time index

4. **Validation**
   - Checksums match
   - Record counts match
   - Search works correctly

### Migration Options

```bash
claudemem-cli migrate [OPTIONS] --source <DB> --destination <CMEM>

Options:
  --batch-size <N>         Records per batch (default: 1000)
  --skip-embeddings        Skip embedding regeneration
  --skip-validation        Skip post-migration validation
  --continue-on-error      Continue on individual record errors
  --log-file <PATH>        Migration log file
  --dry-run                Show what would be done
```

### Handling Migration Warnings

**Common Warnings:**

1. **Duplicate observations:**
   ```
   ⚠ Warning: Duplicate observation ID: obs-abc123
   ```
   **Action:** Check log, duplicates are skipped

2. **Missing embeddings:**
   ```
   ⚠ Warning: Missing embedding for obs-xyz789, regenerating...
   ```
   **Action:** Automatic, will regenerate

3. **Invalid UTF-8:**
   ```
   ⚠ Warning: Invalid UTF-8 in obs-def456, using replacement
   ```
   **Action:** Data may be slightly modified

## API Changes

### API Endpoint Changes

| TypeScript | Rust | Notes |
|-----------|------|-------|
| `POST /observations` | `POST /api/v1/observations` | Versioned API |
| `GET /search` | `GET /api/v1/search` | Versioned API |
| `GET /summaries` | `GET /api/v1/summaries` | Versioned API |
| `SSE /events` | (removed) | Use polling instead |

### Request/Response Changes

**Old (TypeScript):**
```json
POST /observations
{
  "type": "tool_use",
  "content": "...",
  "metadata": {...},
  "timestamp": "2026-02-06T10:00:00Z"
}
```

**New (Rust):**
```json
POST /api/v1/observations
{
  "observation_type": "tool_use",
  "content": "...",
  "metadata": {...},
  "tags": ["tag1", "tag2"]
}
```

### Configuration Changes

**Old (TypeScript config.json):**
```json
{
  "database": "./data/claude-mem.db",
  "chroma": {
    "host": "localhost",
    "port": 8000
  }
}
```

**New (Rust claudemem.toml):**
```toml
[store]
path = "./data/project.cmem"
compression_level = 3

[search]
hybrid_alpha = 0.5
hnsw_m = 16
```

## Rollback Procedure

If you need to rollback to the TypeScript version:

### Step 1: Stop Rust Version

```bash
# Stop API server
pkill -f claudemem-api

# Stop any CLI processes
pkill -f claudemem-cli
```

### Step 2: Restore TypeScript Version

```bash
# Restore database
cp ~/claude-mem/data/claude-mem.db.backup ~/claude-mem/data/claude-mem.db

# Start TypeScript version
cd ~/claude-mem
npm start
```

### Step 3: Verify Rollback

```bash
# Test API
curl http://localhost:37777/health

# Test search
curl http://localhost:37777/search?q=test
```

### Step 4: Sync Data (Optional)

If you've added data to the Rust version, export it first:

```bash
# Export from Rust
claudemem-cli export ~/claude-mem-rust/data/project.cmem \
  --format json \
  --output new-data.json

# Import to TypeScript (requires custom script)
node ~/claude-mem/scripts/import.js new-data.json
```

## Compatibility Notes

### Feature Parity

| Feature | TypeScript | Rust | Notes |
|---------|-----------|------|-------|
| Observation Storage | ✓ | ✓ | Direct replacement |
| AI Compression | ✓ | ✓ | Same Claude API |
| Hybrid Search | ✓ | ✓ | Different implementation |
| SSE Broadcasting | ✓ | ✗ | Use polling |
| Chroma Sync | ✓ | ✗ | Native HNSW instead |
| Hook Scripts | ✓ | ✓ | CLI-based |
| HTTP API | ✓ | ✓ | Mostly compatible |
| MCP Server | ✓ | ✓ | Compatible |
| FFI Bindings | ✓ | ✓ | napi-rs compatible |

### Behavioral Differences

1. **Search Algorithm:**
   - TypeScript: Chroma vector + SQLite
   - Rust: Tantivy + HNSW (RRF)
   - Results may differ slightly in ordering

2. **Compression:**
   - TypeScript: Gzip
   - Rust: Zstd (better ratio)

3. **Concurrency:**
   - TypeScript: Single-threaded (Node.js)
   - Rust: Multi-threaded (Tokio)

### Known Limitations

1. **SSE Broadcasting:** Not implemented in Rust
   - **Workaround:** Use polling every 5-10 seconds

2. **Chroma Integration:** Not supported
   - **Reason:** Native HNSW is faster and in-process

3. **Worker Processes:** Replaced by Hat system
   - **Reason:** More efficient architecture

## Post-Migration Checklist

- [ ] All data migrated successfully
- [ ] Search returns expected results
- [ ] Hook scripts updated
- [ ] API server running
- [ ] FFI integration tested
- [ ] Performance validated
- [ ] Monitoring configured
- [ ] Backup verified

## Performance Validation

After migration, validate performance targets:

```bash
# Run benchmarks
cargo bench --workspace

# Test search latency
time claudemem-cli search project.cmem "test query"
# Expected: <100ms

# Test write throughput
for i in {1..1000}; do
  claudemem-cli put project.cmem --type tool_use --content "Test $i"
done
# Expected: >1000 ops/s

# Check memory usage
ps aux | grep claudemem
# Expected: <50MB
```

## Troubleshooting Migration

### Problem: Migration Fails Midway

**Error:**
```
Error: Migration failed at observation 5000/15234
```

**Solution:**
```bash
# Resume migration
claudemem-cli migrate \
  --source ~/claude-mem/data/claude-mem.db \
  --destination ~/claude-mem-rust/data/project.cmem \
  --resume-from 5000
```

### Problem: Validation Errors

**Error:**
```
✗ Validation failed: Observation count mismatch
```

**Solution:**
```bash
# Check migration log
cat migration.log | grep ERROR

# Re-run with --continue-on-error
claudemem-cli migrate \
  --source ~/claude-mem/data/claude-mem.db \
  --destination ~/claude-mem-rust/data/project.cmem \
  --continue-on-error
```

### Problem: Embeddings Slow

**Symptom:** Migration takes >30 minutes

**Solution:**
```bash
# Skip embeddings, regenerate later
claudemem-cli migrate \
  --source ~/claude-mem/data/claude-mem.db \
  --destination ~/claude-mem-rust/data/project.cmem \
  --skip-embeddings

# Regenerate embeddings in background
claudemem-cli rebuild-index project.cmem --embeddings-only
```

## Getting Help

- **Documentation:** https://docs.claudemem-rust.com
- **Issues:** https://github.com/anthropics/claude-mem-rust/issues
- **Discussions:** https://github.com/anthropics/claude-mem-rust/discussions

## Next Steps

- [Installation Guide](user/installation.md) - Install Rust version
- [Quick Start](user/quickstart.md) - Get started quickly
- [Configuration Reference](user/configuration.md) - Configure Rust version
- [Troubleshooting](user/troubleshooting.md) - Solve common issues
