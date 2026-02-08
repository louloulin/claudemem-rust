# Release Process Guide

This document describes how to create releases for ClaudeMem.

## Automated Release Workflow

ClaudeMem uses GitHub Actions to automatically build release binaries for multiple platforms when you push a version tag.

### Supported Platforms

The release workflow builds binaries for:

- **Linux x86_64** (gnu and musl)
- **macOS x86_64** (Intel)
- **macOS aarch64** (Apple Silicon)
- **Windows x86_64**

### Creating a Release

1. **Update version** (if needed):
   ```bash
   # Edit workspace version in Cargo.toml
   # [workspace.package]
   # version = "0.1.0"  # Update this
   ```

2. **Update CHANGELOG.md**:
   ```bash
   # Add release notes for the new version
   ```

3. **Commit changes**:
   ```bash
   git add Cargo.toml CHANGELOG.md
   git commit -m "chore: prepare release v0.1.0"
   ```

4. **Create and push tag**:
   ```bash
   git tag v0.1.0
   git push origin v0.1.0
   ```

5. **GitHub Actions** will:
   - Build release binaries for all platforms
   - Create a GitHub Release
   - Attach binaries to the release
   - Generate release notes from commits

### What Gets Built

The workflow produces the following binaries:

- `claudemem-x86_64-unknown-linux-gnu.tar.gz`
- `claudemem-x86_64-unknown-linux-musl.tar.gz`
- `claudemem-x86_64-apple-darwin.tar.gz`
- `claudemem-aarch64-apple-darwin.tar.gz`
- `claudemem-x86_64-pc-windows-msvc.exe.zip`

### Verification

After the release is created:

1. Visit the [Releases page](https://github.com/thedotmack/claude-mem/releases)
2. Download the appropriate binary for your platform
3. Follow the installation instructions in `docs/INSTALL.md`
4. Verify the binary works:
   ```bash
   claudemem --version
   ```

### Pre-release Versions

For test releases or beta versions:

```bash
git tag v0.1.0-beta.1
git push origin v0.1.0-beta.1
```

### Rolling Back a Release

If you need to remove a release:

1. Delete the tag:
   ```bash
   git tag -d v0.1.0
   git push origin :refs/tags/v0.1.0
   ```

2. Delete the release from GitHub Releases page

3. Create a new tag with corrected version

## Workflow Details

The release workflow is defined in `.github/workflows/release.yml`:

- **Triggers**: Push of tags matching `v*.*.*`
- **Permissions**: Requires `contents: write` to create releases
- **Jobs**:
  1. `build-release`: Builds binaries for all platforms in parallel
  2. `create-release`: Creates GitHub release with all binaries

## Manual Testing Before Release

Before creating a release tag:

```bash
# Run full test suite
cargo test --all-features

# Build release binary locally
cargo build --release

# Test the binary
./target/release/claudemem --version
./target/release/claudemem --help

# Run integration tests
./target/release/claudemem init test-store.cmem
./target/release/claudemem add --store test-store.cmem --content "Test memory"
```

## Updating Installation Guide

After creating the first release, update `docs/INSTALL.md` with actual release URLs:

```markdown
### macOS (Intel)

```bash
curl -L https://github.com/thedotmack/claude-mem/releases/download/v0.1.0/claudemem-x86_64-apple-darwin.tar.gz | tar xz
chmod +x claudemem
```
```

## Security Considerations

- All binaries are stripped to reduce size
- No debug information included
- Built with optimizations enabled (`opt-level = 3`, `lto = true`)
- Consider adding GPG signatures for future releases

## Related Documentation

- `CHANGELOG.md` - Version history
- `docs/INSTALL.md` - Installation instructions
- `.github/workflows/release.yml` - Release workflow definition
