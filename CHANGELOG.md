# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-02-06

### Added
- Initial release of claudemem-rust
- Core memory management with vector embeddings
- Persistent storage with compression (Zstd)
- REST API with CRUD operations
- FFI bindings for Node.js integration
- CLI tool for memory management
- Comprehensive documentation
- Migration guide from TypeScript version

### Features
- **claudemem-core**: Core data structures and business logic
  - Memory and Observation types
  - Vector embedding support
  - Timestamp and metadata management
- **claudemem-store**: Storage layer
  - In-memory storage
  - Persistent file storage with compression
  - JSON-based serialization
- **claudemem-api**: HTTP API
  - REST endpoints for memory operations
  - Health check endpoint
  - Error handling and validation
- **claudemem-ffi**: Foreign Function Interface
  - C-compatible bindings
  - Node.js native addon support
- **claudemem-cli**: Command-line interface
  - Memory management commands
  - Configuration and utility tools

### Performance
- Sub-millisecond read/write operations
- Efficient compression (3-5x reduction)
- Zero-copy FFI operations where possible

### Documentation
- Installation guide
- Quick start tutorial
- Configuration reference
- Architecture documentation
- Migration guide from TypeScript
- Troubleshooting guide

### Tested
- Unit tests for all modules
- Integration tests for storage layer
- FFI bindings tested
- API endpoint validation

