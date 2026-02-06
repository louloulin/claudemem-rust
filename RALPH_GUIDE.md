# Ralph Migration Guide for Claude-Mem

This guide explains how to use Ralph to execute the claude-mem migration from TypeScript to Rust.

## Quick Start

### 1. Install Ralph

```bash
# From the ralph directory
cd ralph
cargo install --path .
```

### 2. Navigate to Migration Directory

```bash
cd claudemem-rust
```

### 3. Run Migration

```bash
# Start the full migration
./migrate.sh

# Or use Ralph directly
ralph run -c claudemem-migration.yml -p "Migrate claude-mem to Rust"
```

## Phased Migration

You can run specific phases individually:

```bash
# Phase 0: Planning
./migrate.sh plan

# Phase 1: Infrastructure
./migrate.sh infra

# Phase 2: Storage
./migrate.sh storage

# Phase 3: Hats
./migrate.sh hats

# Phase 4: FFI
./migrate.sh ffi

# Phase 5: API
./migrate.sh api

# Phase 6: Data Migration
./migrate.sh migrate

# Phase 7: Testing
./migrate.sh test

# Phase 8: Documentation
./migrate.sh docs

# Phase 9: Release
./migrate.sh release
```

## Hat System Overview

The migration uses 11 Ralph Hats:

### 1. Planner Hat
- **Trigger**: `migration.start`
- **Publishes**: `plan.ready`
- **Purpose**: Analyzes TypeScript codebase and creates migration plan

### 2. Infrastructure Hat
- **Trigger**: `plan.ready`
- **Publishes**: `infrastructure.ready`
- **Purpose**: Sets up Rust project structure and build tools

### 3. Core Types Hat
- **Trigger**: `infrastructure.ready`
- **Publishes**: `core_types.ready`
- **Purpose**: Implements core data types (Observation, Summary, Session, etc.)

### 4. Storage Hat
- **Trigger**: `core_types.ready`
- **Publishes**: `storage.ready`
- **Purpose**: Implements Memvid-inspired storage engine

### 5. Hats Implementation Hat
- **Trigger**: `storage.ready`
- **Publishes**: `hats.ready`
- **Purpose**: Implements Ralph-style Hat orchestration system

### 6. FFI Hat
- **Trigger**: `hats.ready`
- **Publishes**: `ffi.ready`
- **Purpose**: Builds Node.js ↔ Rust FFI bridge

### 7. API Hat
- **Trigger**: `ffi.ready`
- **Publishes**: `api.ready`
- **Purpose**: Implements HTTP API using Axum

### 8. Migration Hat
- **Trigger**: `api.ready`
- **Publishes**: `migration.complete`
- **Purpose**: Migrates data from SQLite to .cmem

### 9. Tester Hat
- **Trigger**: `migration.complete`
- **Publishes**: `testing.complete`
- **Purpose**: Comprehensive testing and validation

### 10. Documentation Hat
- **Trigger**: `testing.complete`
- **Publishes**: `docs.complete`
- **Purpose**: Creates all documentation

### 11. Release Hat
- **Trigger**: `docs.complete`
- **Publishes**: `release.complete`
- **Purpose**: Prepares and executes release

## Event Flow

```
migration.start
    ↓
plan.ready
    ↓
infrastructure.ready
    ↓
core_types.ready
    ↓
storage.ready
    ↓
hats.ready
    ↓
ffi.ready
    ↓
api.ready
    ↓
migration.complete
    ↓
testing.complete
    ↓
docs.complete
    ↓
release.complete
```

## Monitoring Progress

### Check Loop Status

```bash
ralph loops
```

### View Diagnostics

```bash
# View latest diagnostics
ralph diagnostics

# Open diagnostics directory
open .ralph/diagnostics/
```

### Check Tasks

```bash
# View active tasks
cat .ralph/agent/tasks.jsonl | grep '"status": "in_progress"'
```

### Check Memories

```bash
# View persistent learning
cat .ralph/agent/memories.md
```

## Troubleshooting

### Hat Not Triggering

If a hat is not being triggered:

1. Check the event log:
   ```bash
   jq 'select(.type == "event")' .ralph/diagnostics/*/orchestration.jsonl
   ```

2. Verify hat subscriptions in `claudemem-migration.yml`

3. Check for errors in diagnostics

### Loop Terminating Early

If the loop terminates before completion:

1. Check termination reason in diagnostics
2. Verify completion promise: `migration.complete`
3. Check for errors in agent output

### Build Failures

If a hat encounters build failures:

1. Check the error logs
2. Run cargo commands manually to debug
3. Check dependencies in Cargo.toml

## Backpressure and Quality Gates

Each hat has backpressure mechanisms:

- **Planner**: Must identify all dependencies
- **Infrastructure**: All crates must compile
- **Core Types**: >80% test coverage required
- **Storage**: Crash-safe WAL must work
- **Hats**: Event routing must work correctly
- **FFI**: Must work from Node.js
- **API**: All endpoints must respond
- **Migration**: 100% data integrity required
- **Tester**: Zero known bugs
- **Documentation**: All examples tested
- **Release**: All platforms build successfully

## Custom Prompts

You can provide custom prompts to Ralph:

```bash
# Focus on a specific aspect
./migrate.sh "Implement the storage layer with special attention to WAL performance"

# Debug a specific issue
./migrate.sh "Debug why the FFI bridge is not compiling on macOS"

# Skip ahead (use with caution)
./migrate.sh "Jump to Phase 5 and implement the HTTP API"
```

## Interrupting and Resuming

### Interrupt the Loop

```bash
# Press Ctrl+C or send SIGINT
kill -SIGINT <ralph-pid>
```

### Resume from Checkpoint

Ralph maintains state in `.ralph/`. To resume:

```bash
# Just run again - Ralph will detect the state
./migrate.sh
```

### Reset and Start Over

```bash
# Remove Ralph state (WARNING: loses progress)
rm -rf .ralph/
./migrate.sh
```

## Configuration

### Adjust Max Iterations

Edit `claudemem-migration.yml`:

```yaml
loop:
  max_iterations: 200  # Increase for complex migrations
```

### Enable RObot (Human-in-the-Loop)

Edit `claudemem-migration.yml`:

```yaml
RObot:
  enabled: true
  timeout_seconds: 300
```

### Change Backend

Edit `claudemem-migration.yml`:

```yaml
backend:
  provider: claude  # or kiyo, gemini
  model: claude-sonnet-4-5-20250929
```

## Best Practices

### 1. Start Fresh

Always start with a clean state:
```bash
rm -rf .ralph/
cargo clean
```

### 2. Monitor Progress

Keep terminals open for:
- Ralph output
- Diagnostics (tail logs)
- Task list (watch tasks.jsonl)

### 3. Check After Each Hat

After each hat completes:
1. Run `cargo test`
2. Run `cargo clippy`
3. Check diagnostics for errors
4. Verify deliverables

### 4. Commit Frequently

After each successful phase:
```bash
git add .
git commit -m "Complete Phase X: <phase name>"
```

### 5. Document Issues

If issues arise:
1. Document in `.ralph/issues/`
2. Create task in scratchpad
3. Let Ralph handle it in next iteration

## Advanced Usage

### Parallel Hats

Ralph can run multiple hats in parallel if they don't depend on each other:

```bash
# Ralph will detect parallelizable operations automatically
ralph run -c claudemem-migration.yml -p "Execute migration with maximum parallelism"
```

### Custom Hat Configuration

You can modify hats in `claudemem-migration.yml`:

```yaml
hats:
  custom_hat:
    name: "My Custom Hat"
    triggers: ["custom.event"]
    publishes: ["custom.done"]
    instructions: |
      Your custom instructions here
```

### Environment Variables

Set environment variables:

```bash
# Claude API key
export ANTHROPIC_API_KEY="your-key"

# Ralph diagnostics
export RALPH_DIAGNOSTICS=1

# Log level
export RUST_LOG=debug
```

## Getting Help

### Ralph Help

```bash
ralph --help
ralph run --help
```

### Check Ralph Version

```bash
ralph --version
```

### Claude-Mem Resources

- Migration Design: `claudedocs/CLAUDE-MEM-RUST-MIGRATION.md`
- Analysis Summary: `claudedocs/RALPHX-ANALYSIS-SUMMARY.md`
- Progress Tracker: `claudemem-rust/PROGRESS.md`
- Main README: `claudemem-rust/README.md`

## Summary

Ralph provides a powerful, event-driven way to orchestrate the complex migration from TypeScript to Rust. The Hat system ensures each phase is completed correctly before moving to the next, with backpressure mechanisms maintaining quality throughout the process.

Key benefits:
- ✅ Automated phase progression
- ✅ Quality gates at each step
- ✅ Persistent learning across sessions
- ✅ Human-in-the-loop when needed
- ✅ Comprehensive diagnostics
- ✅ Easy to monitor and debug

Happy migrating! 🚀
