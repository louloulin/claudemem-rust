# Installation Guide

This guide covers installing Claude-Mem Rust on your system.

## Table of Contents

- [Prerequisites](#prerequisites)
- [Installation Methods](#installation-methods)
- [Building from Source](#building-from-source)
- [Installation Verification](#installation-verification)
- [Upgrading](#upgrading)
- [Uninstallation](#uninstallation)

## Prerequisites

### Required

- **Rust**: 1.75 or later
- **Cargo**: Included with Rust
- **Git**: For cloning the repository

### Optional (for FFI)

- **Node.js**: 20+ (for Node.js FFI bindings)
- **npm**: Included with Node.js

## Installation Methods

### Method 1: Build from Source (Recommended)

This is the recommended method for development and customization.

#### Step 1: Install Rust

If you don't have Rust installed:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

Verify installation:

```bash
rustc --version
cargo --version
```

Expected output:
```
rustc 1.75.0 (or later)
cargo 1.75.0 (or later)
```

#### Step 2: Clone the Repository

```bash
git clone https://github.com/anthropics/claude-mem-rust.git
cd claude-mem-rust
```

#### Step 3: Build the Project

```bash
# Build all crates in debug mode (faster)
cargo build --workspace

# Build in release mode (optimized, slower)
cargo build --release --workspace
```

The release build is recommended for production use.

### Method 2: Pre-built Binaries (Future)

Pre-built binaries will be available for download once the project reaches release stability.

```bash
# Download (example)
curl -L https://github.com/anthropics/claude-mem-rust/releases/download/v0.1.0/claudemem-cli-darwin-amd64 -o claudemem-cli
chmod +x claudemem-cli

# Verify
./claudemem-cli --version
```

### Method 3: Cargo Install (Future)

Once published to crates.io:

```bash
cargo install claudemem-cli
```

## Building from Source

### Full Build with All Components

```bash
# Build everything
cargo build --release --workspace

# Run tests
cargo test --workspace

# Generate documentation
cargo doc --no-deps --workspace
```

### Build Specific Components

```bash
# Build only the CLI
cargo build --release -p claudemem-cli

# Build only the FFI bindings
cargo build --release -p claudemem-ffi

# Build only the API server
cargo build --release -p claudemem-api
```

### Build with Custom Features

```bash
# Build with benchmarking features
cargo build --release --workspace --features benchmarks

# Build without FFI support
cargo build --release --workspace --no-default-features
```

## Installation Verification

### Verify CLI Installation

```bash
cargo run -p claudemem-cli -- --version
```

Expected output:
```
claudemem-cli 0.1.0
```

### Verify Core Functionality

```bash
# Create a test store
cargo run -p claudemem-cli -- create test.cmem

# Add an observation
cargo run -p claudemem-cli -- put test.cmem --type tool_use --content "Read file"

# Search
cargo run -p claudemem-cli -- search test.cmem "file"

# Clean up
rm test.cmem
```

### Run Test Suite

```bash
# Run all tests
cargo test --workspace

# Run with output
cargo test --workspace -- --nocapture

# Run specific test
cargo test --workspace test_observation_creation
```

Expected output:
```
test result: ok. 101 passed; 0 failed; 0 ignored
```

## Platform-Specific Notes

### macOS

Install Xcode Command Line Tools:

```bash
xcode-select --install
```

### Linux

Install build essentials:

```bash
# Ubuntu/Debian
sudo apt-get install build-essential

# Fedora/RHEL
sudo dnf groupinstall "Development Tools"
```

### Windows

Use WSL2 or MSYS2 for the best experience. Native Windows support is experimental.

```powershell
# Using WSL2
wsl --install
```

## Upgrading

### From Git Repository

```bash
# Pull latest changes
git pull origin main

# Update dependencies
cargo update

# Rebuild
cargo build --release --workspace
```

### Data Migration

When upgrading between major versions:

```bash
# Backup your data
cp my-memories.cmem my-memories.cmem.backup

# Run migration if needed
cargo run -p claudemem-cli -- migrate my-memories.cmem
```

## Uninstallation

### Remove Built Binaries

```bash
# Remove build artifacts
cargo clean

# Remove release binaries
rm -rf target/release
```

### Remove from Cargo (if installed via cargo install)

```bash
cargo uninstall claudemem-cli
```

### Remove Source Code

```bash
# Navigate out of the directory
cd ..

# Remove repository
rm -rf claude-mem-rust
```

## Troubleshooting

### Build Errors

**Problem:** `error: linker not found`

**Solution:** Install platform-specific build tools (see Platform-Specific Notes above)

### Compilation Takes Too Long

**Problem:** First build is slow

**Solution:** This is normal. Rust compiles from scratch. Subsequent builds will be faster due to caching.

### Dependency Conflicts

**Problem:** Version conflicts in Cargo.toml

**Solution:**
```bash
cargo update
cargo build --workspace
```

## Next Steps

- [Quick Start Guide](quickstart.md) - Start using Claude-Mem Rust
- [Configuration Reference](configuration.md) - Configure your installation
- [CLI Usage Guide](cli.md) - Learn CLI commands
