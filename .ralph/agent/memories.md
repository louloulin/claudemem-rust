# Memories

## Patterns

## Decisions

### mem-1770365800-e728
> Decision: Keep bincode 1.3.3 for v0.1.0 despite unmaintained status (RUSTSEC-2025-0141). Justification: (1) File format stability for initial release, (2) No active exploits - advisory is 'unmaintained' not vulnerability, (3) Limited surface area - only storage serialization, (4) Will replace in v0.2.0 with file format version bump using bincode 2.0. Mitigation: Documented in SECURITY.md and CHANGELOG.md, created P2 task for v0.2.0 migration.
<!-- tags: security, dependencies, bincode, release | created: 2026-02-06 -->

### mem-1770365237-873b
> tantivy 0.25.0 (latest) still uses lru 0.12.5 with RUSTSEC-2026-0002 unsound issue. Accepted as upstream dependency risk for v0.1.0. No tantivy version with fixed lru exists yet. Monitor for tantivy updates.
<!-- tags: security, dependencies, tantivy | created: 2026-02-06 -->

## Fixes

### mem-1770367762-2c24
> Task recovery: Found two tasks (task-1770339717-2a89, task-1770339718-232e) with non-existent blockers. Verified both phases were actually complete (Documentation: 6 files including README, CHANGELOG, SECURITY; Release: all pre-release checks passed). Closed both tasks and emitted docs.complete event. Recovery complete.
<!-- tags: task-management, recovery | created: 2026-02-06 -->

### mem-1770365224-fa63
> Network workaround: Use CARGO_NET_OFFLINE=true or wait for better connectivity when cargo check hangs with timeout. Offline mode works if dependencies are already cached.
<!-- tags: tooling, network, cargo | created: 2026-02-06 -->

### mem-1770364763-ec64
> cargo check hangs with network timeouts when updating crates.io index. Error: [28] Timeout was reached (Operation too slow. Less than 10 bytes/sec transferred the last 30 seconds). Workaround: Wait for better network or use offline mode. Impact: Can't verify dependency updates immediately.
<!-- tags: tooling, network, cargo | created: 2026-02-06 -->

## Context
