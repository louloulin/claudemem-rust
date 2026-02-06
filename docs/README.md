# Claude-Mem Rust Documentation

**Version:** 0.1.0
**Status:** Migration in Progress
**Last Updated:** 2026-02-06

## Overview

Claude-Mem Rust is a high-performance Rust implementation of Claude-Mem, providing intelligent memory management and context injection for Claude Code. This documentation covers installation, usage, API reference, and migration guides.

## Documentation Structure

### User Documentation
- [Installation Guide](user/installation.md) - Setup and installation instructions
- [Quick Start](user/quickstart.md) - Get started in 5 minutes
- [Configuration Reference](user/configuration.md) - Configuration options and environment variables
- [Hooks System](user/hooks.md) - Hooks for context building lifecycle events
- [CLI Usage Guide](user/cli.md) - Command-line interface reference
- [Troubleshooting](user/troubleshooting.md) - Common issues and solutions

### Developer Documentation
- [Architecture Overview](developer/architecture.md) - System design and components
- [API Documentation](developer/api.md) - Rust API reference (rustdoc)
- [Hooks Internals](developer/hooks-internals.md) - Hooks system architecture and implementation
- [FFI Integration Guide](developer/ffi.md) - Node.js integration via napi-rs
- [Contributing Guide](developer/contributing.md) - Development workflow and contribution guidelines
- [Code Organization](developer/code-organization.md) - Project structure and module layout

### Migration Documentation
- [Migration Guide](migration/migration-guide.md) - Migrating from TypeScript version
- [Data Migration Process](migration/data-migration.md) - Converting existing data
- [Rollback Procedure](migration/rollback.md) - Rolling back to TypeScript version
- [Compatibility Notes](migration/compatibility.md) - API compatibility and differences

## Quick Links

- **GitHub Repository**: [claude-mem-rust](https://github.com/anthropics/claude-mem-rust)
- **TypeScript Version**: [claude-mem](https://github.com/anthropics/claude-mem)
- **Issue Tracker**: [GitHub Issues](https://github.com/anthropics/claude-mem-rust/issues)
- **Changelog**: [CHANGELOG.md](../CHANGELOG.md)

## Performance Benchmarks

| Metric | TypeScript | Rust (Target) | Improvement |
|--------|-----------|---------------|-------------|
| Startup Time | ~2s | ~50ms | **40x** |
| Memory Usage | ~150MB | ~20MB | **7.5x** |
| Write Throughput | ~500 ops/s | ~5000 ops/s | **10x** |
| Search Latency | ~200ms | ~50ms | **4x** |
| Storage Size | ~100MB | ~30MB | **3.3x** |

## Getting Started

1. **Install Prerequisites**
   ```bash
   # Install Rust
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

   # Install Node.js (for FFI)
   brew install node
   ```

2. **Build the Project**
   ```bash
   cargo build --release
   ```

3. **Run Tests**
   ```bash
   cargo test --workspace
   ```

4. **Create Your First Store**
   ```bash
   cargo run -p claudemem-cli -- create my-memories.cmem
   ```

## Support

- **Documentation**: See the sections above
- **Issues**: Report bugs on [GitHub Issues](https://github.com/anthropics/claude-mem-rust/issues)
- **Discussions**: Join the [GitHub Discussions](https://github.com/anthropics/claude-mem-rust/discussions)

## License

MIT License - see [LICENSE](../LICENSE) for details.
