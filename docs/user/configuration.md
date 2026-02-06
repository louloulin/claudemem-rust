# Configuration Reference

Complete guide to configuring Claude-Mem Rust.

## Table of Contents

- [Configuration Files](#configuration-files)
- [Environment Variables](#environment-variables)
- [Store Configuration](#store-configuration)
- [Search Configuration](#search-configuration)
- [Compression Settings](#compression-settings)
- [Performance Tuning](#performance-tuning)
- [FFI Configuration](#ffi-configuration)

## Configuration Files

### Default Configuration Locations

Claude-Mem Rust looks for configuration in this order:

1. `./claudemem.toml` (current directory)
2. `~/.config/claudemem/config.toml` (user config)
3. `/etc/claudemem/config.toml` (system config)

### Example Configuration File

```toml
# claudemem.toml

[store]
# Default compression level (1-21, default: 3)
compression_level = 3

# WAL size limit in MB (default: 64)
wal_size_mb = 64

# Auto-checkpoint interval in seconds (default: 300)
checkpoint_interval_sec = 300

[search]
# Hybrid search weights
hybrid_alpha = 0.5  # Balance between lex and vec (0.0-1.0)

# HNSW parameters
hnsw_m = 16        # Number of bidirectional links
hnsw_ef_construction = 200  # Build-time accuracy

# Tantivy parameters
tantivy_docstore_compression = "Snappy"

[compression]
# AI compression settings
ai_provider = "anthropic"
ai_model = "claude-3-5-sonnet-20241022"
ai_max_tokens = 4096
ai_temperature = 0.3

[api]
# HTTP API settings
host = "127.0.0.1"
port = 37777
cors_enabled = true
cors_origins = ["http://localhost:3000"]

[logging]
level = "info"
format = "json"  # or "pretty"
file = "/var/log/claudemem/app.log"
```

## Environment Variables

### Store Configuration

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| `CLAUDEMEM_STORE_PATH` | Path | `./default.cmem` | Default store file path |
| `CLAUDEMEM_COMPRESSION_LEVEL` | Int | `3` | Zstd compression (1-21) |
| `CLAUDEMEM_WAL_SIZE_MB` | Int | `64` | WAL size limit in MB |
| `CLAUDEMEM_CHECKPOINT_INTERVAL` | Int | `300` | Auto-checkpoint seconds |

### Search Configuration

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| `CLAUDEMEM_HYBRID_ALPHA` | Float | `0.5` | Hybrid search balance (0=lex only, 1=vec only) |
| `CLAUDEMEM_HNSW_M` | Int | `16` | HNSW graph connectivity |
| `CLAUDEMEM_HNSW_EF_CONSTRUCTION` | Int | `200` | HNSW build accuracy |
| `CLAUDEMEM_SEARCH_TOP_K` | Int | `10` | Default top-K results |

### API Configuration

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| `CLAUDEMEM_API_HOST` | String | `127.0.0.1` | API bind address |
| `CLAUDEMEM_API_PORT` | Int | `37777` | API port |
| `CLAUDEMEM_CORS_ENABLED` | Bool | `true` | Enable CORS |
| `CLAUDEMEM_API_KEY` | String | (none) | Optional API key |

### Compression Configuration

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| `CLAUDEMEM_AI_PROVIDER` | String | `anthropic` | AI provider (anthropic, openai) |
| `CLAUDEMEM_AI_MODEL` | String | `claude-3-5-sonnet` | Model name |
| `CLAUDEMEM_AI_MAX_TOKENS` | Int | `4096` | Max tokens in summary |
| `CLAUDEMEM_AI_TEMPERATURE` | Float | `0.3` | AI temperature (0.0-1.0) |

### Logging Configuration

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| `CLAUDEMEM_LOG_LEVEL` | String | `info` | Log level (trace, debug, info, warn, error) |
| `CLAUDEMEM_LOG_FORMAT` | String | `json` | Log format (json, pretty) |
| `CLAUDEMEM_LOG_FILE` | Path | (none) | Log file path |

## Store Configuration

### Compression Levels

Zstd compression levels balance speed and size:

| Level | Speed | Ratio | Use Case |
|-------|-------|-------|----------|
| 1-3 | Fast | 2-3x | Development, frequent writes |
| 4-9 | Medium | 3-5x | Production (recommended: 3) |
| 10-15 | Slow | 5-7x | Archival, space-constrained |
| 16-21 | Very Slow | 7-10x | Maximum compression |

**Configuration:**
```toml
[store]
compression_level = 3  # Recommended default
```

**Environment Variable:**
```bash
export CLAUDEMEM_COMPRESSION_LEVEL=3
```

### WAL Configuration

The Write-Ahead Log ensures crash safety:

```toml
[store]
# WAL size in MB (1-1024)
wal_size_mb = 64

# Checkpoint interval (60-3600 seconds)
checkpoint_interval_sec = 300

# Disable WAL for testing (NOT recommended for production)
wal_enabled = true
```

**Trade-offs:**
- **Larger WAL**: Better crash recovery, longer sync times
- **Smaller WAL**: Faster syncs, more frequent checkpoints
- **Recommended**: 64MB for most workloads

## Search Configuration

### Hybrid Search Alpha

Controls the balance between lexical and vector search:

```toml
[search]
# 0.0 = lexical only (Tantivy BM25)
# 0.5 = balanced (default)
# 1.0 = vector only (HNSW)
hybrid_alpha = 0.5
```

**Guidelines:**
- **Code search**: 0.3 (favor exact matches)
- **Semantic search**: 0.7 (favor meaning)
- **General use**: 0.5 (balanced)

### HNSW Parameters

```toml
[search.hnsw]
# Number of bidirectional links (higher = more accurate, slower)
m = 16

# Build-time accuracy (higher = better index, slower build)
ef_construction = 200

# Query-time accuracy (higher = better results, slower search)
ef_search = 50
```

**Performance Impact:**

| M | EF Construction | Build Time | Recall | Search Speed |
|---|-----------------|------------|--------|--------------|
| 8 | 100 | Fast | 85% | Very Fast |
| 16 | 200 | Medium | 95% | Fast (default) |
| 24 | 400 | Slow | 98% | Medium |

### Tantivy Parameters

```toml
[search.tantivy]
# Docstore compression
docstore_compression = "Snappy"  # or "LZ4", "None"

# Indexing settings
docstore_compression_block_size = 65536

# Query settings
tantivy_search_cache_num_docs = 1000
```

## Compression Settings

### AI Compression

```toml
[compression.ai]
# Provider: anthropic, openai, or custom
provider = "anthropic"

# Model selection
model = "claude-3-5-sonnet-20241022"

# Generation parameters
max_tokens = 4096
temperature = 0.3  # Lower = more focused

# API configuration
api_key = "sk-ant-..."  # or set ANTHROPIC_API_KEY env var
timeout_sec = 30
retries = 3
```

### Custom AI Provider

```toml
[compression.ai]
provider = "custom"

# Custom endpoint
endpoint = "https://api.example.com/v1/compress"

# Headers (for authentication)
headers = { Authorization = "Bearer $TOKEN" }

# Request/Response format
request_format = "openai"  # or "anthropic", "custom"
response_format = "openai"
```

## Performance Tuning

### Memory Usage

```toml
[performance]
# Maximum memory for indices (MB)
index_memory_mb = 256

# Vector cache size
vector_cache_mb = 128

# Observation cache size
observation_cache_mb = 64
```

### Concurrency

```toml
[performance]
# Number of indexer threads
indexer_threads = 4

# Number of search threads
search_threads = 2

# Write queue size
write_queue_size = 1000
```

**CPU-Based Guidelines:**
- **4 cores**: `indexer_threads = 2`, `search_threads = 2`
- **8 cores**: `indexer_threads = 4`, `search_threads = 4`
- **16+ cores**: `indexer_threads = 8`, `search_threads = 8`

### I/O Optimization

```toml
[performance]
# Enable memory-mapped I/O
mmap_enabled = true

# I/O queue depth
io_queue_depth = 32

# Sync strategy: immediate, batch, or lazy
sync_strategy = "batch"

# Batch sync interval (milliseconds)
sync_interval_ms = 100
```

## FFI Configuration

### Node.js Integration

```toml
[ffi]
# Enable napi-rs bindings
enabled = true

# Runtime configuration
runtime = "nodejs"  # or "bun", "deno"

# Async support
async_runtime = "tokio"

# Zero-copy mode
zero_copy = true  # Requires careful memory management
```

### Python Integration (Future)

```toml
[ffi.python]
# Enable PyO3 bindings
enabled = false

# Python version (3.8, 3.9, 3.10, 3.11)
python_version = "3.11"

# Module name
module_name = "claudemem"
```

## Logging Configuration

### Log Levels

```toml
[logging]
# Levels: trace, debug, info, warn, error
level = "info"

# Per-module overrides
[logging.modules]
claudemem_store = "debug"
claudemem_api = "warn"
```

### Log Formats

```toml
[logging]
# Format: json or pretty
format = "json"

# Include timestamp
include_timestamp = true

# Include module name
include_module = true

# Include thread ID
include_thread_id = false
```

### Log Outputs

```toml
[logging]
# Log to file
file = "/var/log/claudemem/app.log"

# Log rotation
rotate = true
max_size_mb = 100
max_files = 10

# Also log to stdout
stdout = true
```

## Advanced Configuration

### Custom Indexers

```toml
[indexers.custom]
# Enable custom indexing plugins
enabled = false

# Plugin paths
plugins = ["./indexers/custom_index.so"]

# Plugin configuration
[indexers.custom.my_indexer]
setting_1 = "value1"
setting_2 = 42
```

### Experimental Features

```toml
[experimental]
# Enable experimental features (use with caution!)
enable_hybrid_search_v2 = false
enable_compression_v2 = false
enable_async_indexing = false
```

## Configuration Examples

### Development Setup

```toml
[store]
compression_level = 1  # Fast compression
wal_size_mb = 16      # Smaller WAL

[search]
hybrid_alpha = 0.5
hnsw_m = 8            # Faster indexing

[logging]
level = "debug"
format = "pretty"
```

### Production Setup

```toml
[store]
compression_level = 3  # Balanced
wal_size_mb = 64      # Standard WAL
checkpoint_interval_sec = 300

[search]
hybrid_alpha = 0.5
hnsw_m = 16           # Better accuracy
hnsw_ef_construction = 200

[performance]
indexer_threads = 4
search_threads = 2
mmap_enabled = true

[logging]
level = "info"
format = "json"
file = "/var/log/claudemem/app.log"
rotate = true
```

### High-Performance Setup

```toml
[store]
compression_level = 6  # Better compression
wal_size_mb = 256     # Larger WAL

[search]
hybrid_alpha = 0.5
hnsw_m = 24           # Best accuracy
hnsw_ef_construction = 400

[performance]
index_memory_mb = 1024
vector_cache_mb = 512
observation_cache_mb = 256
indexer_threads = 8
search_threads = 4
```

## Configuration Validation

Validate your configuration:

```bash
cargo run -p claudemem-cli -- config validate claudemem.toml
```

**Output:**
```
✓ Configuration valid
✓ Store settings: OK
✓ Search settings: OK
⚠ Performance: Consider increasing indexer_threads for 16-core system
✓ Logging: OK
```

## Next Steps

- [CLI Usage Guide](cli.md) - Use configured CLI
- [API Documentation](../developer/api.md) - API configuration
- [Troubleshooting](troubleshooting.md) - Configuration issues
