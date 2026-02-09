# Spec: Claude Code Plugin Architecture Implementation

**Status**: Draft
**Version**: 1.0
**Date**: 2026-02-08
**Event**: `spec.start`

## Summary

Implement a comprehensive Claude Code plugin architecture in Rust that achieves full feature parity with the TypeScript claude-mem plugin, extending beyond the current MCP server implementation to include custom commands, runtime hooks, custom modes, and UI integrations.

## Background

### Current State Analysis

**TypeScript claude-mem (9.0.16)**:
- Location: `../claude-mem/`
- Plugin architecture: Full Claude Code plugin with multiple integration layers
- Components:
  - `.claude-plugin/marketplace.json` - Plugin discovery and metadata
  - `plugin/commands/` - Custom slash commands (do.md, make-plan.md)
  - `plugin/hooks/` - Runtime hooks for session/code operations
  - `plugin/modes/` - Custom behavioral modes
  - `plugin/ui/` - UI components and extensions
  - `plugin/scripts/` - Automation and integration scripts
  - MCP server integration (via `.mcp.json`)

**Rust claudemem-rust (v0.1.0)**:
- Location: `./claudemem-rust/`
- Current implementation: MCP server ONLY
- Completion: 99.5% of CORE + MCP features
- Missing: 100% of Claude Code plugin layer (commands, hooks, modes, UI)

### Critical Gap Identified

The previous "99.5% complete" assessment compared ONLY:
- Core storage engine ✅
- MCP protocol implementation ✅
- REST API ✅
- CLI tools ✅
- Daemon ✅

But completely missed:
- Claude Code plugin commands (0%)
- Runtime hooks (0%)
- Custom modes (0%)
- UI components (0%)
- Plugin marketplace integration (0%)

**True completion status: ~60%** when considering full Claude Code plugin feature parity.

## Objectives

### Primary Objective
Implement a comprehensive Claude Code plugin architecture in Rust that provides the same user experience and integration depth as the TypeScript version.

### Secondary Objectives
1. Research and document Claude Code plugin architecture patterns
2. Design a Rust-native plugin system that leverages Rust's safety and performance
3. Create a migration path for existing TypeScript claude-mem users
4. Establish best practices for Rust-based Claude Code plugins
5. Enable the Rust version to be a drop-in replacement for TypeScript claude-mem

## Given-When-Then Acceptance Criteria

### Scenario 1: Plugin Discovery and Installation

**GIVEN** a user has Claude Code installed
**WHEN** they search for memory plugins in the marketplace
**THEN** they should find claudemem-rust plugin with:
- Clear description of capabilities
- Version information
- Installation instructions
- Compatibility matrix (Claude Code version, OS, architecture)

**Acceptance Tests**:
- [ ] `marketplace.json` exists with valid schema
- [ ] Plugin metadata includes name, version, description, homepage
- [ ] Plugin can be discovered via Claude Code marketplace search
- [ ] Installation instructions are clear and tested

### Scenario 2: Custom Slash Commands

**GIVEN** claudemem-rust plugin is installed
**WHEN** user types `/mem-do` or `/mem-make-plan` in Claude Code
**THEN** custom commands execute with:
- Proper argument parsing
- Integration with claudemem store
- Rich output formatting
- Error handling and user feedback

**Acceptance Tests**:
- [ ] `/mem-do` command executes custom actions
- [ ] `/mem-make-plan` command creates structured plans
- [ ] Commands autocomplete in Claude Code interface
- [ ] Command help text is available
- [ ] Commands integrate with Rust backend (MCP server)
- [ ] Performance: command execution <100ms for local operations

### Scenario 3: Runtime Hooks

**GIVEN** claudemem-rust plugin is active
**WHEN** user performs actions in Claude Code (session start, code edit, file save)
**THEN** hooks trigger automatically:
- Session lifecycle hooks capture context
- Code operation hooks track changes
- Memory hooks automatically store important information
- Hooks don't block user operations (<50ms overhead)

**Acceptance Tests**:
- [ ] Session start hook captures session metadata
- [ ] Session end hook generates summary
- [ ] Code edit hook tracks file changes
- [ ] File save hook indexes new content
- [ ] Hook execution time <50ms (p95)
- [ ] Hooks can be enabled/disabled via configuration
- [ ] Hook failures don't crash Claude Code

### Scenario 4: Custom Modes

**GIVEN** claudemem-rust plugin is installed
**WHEN** user activates a custom mode (e.g., "brainstorming", "introspection")
**THEN** mode-specific behaviors activate:
- Custom prompts and system messages
- Specialized tool availability
- Mode-specific memory retrieval patterns
- Visual indication of active mode

**Acceptance Tests**:
- [ ] "brainstorming" mode activates with specialized prompts
- [ ] "introspection" mode enables self-reflection tools
- [ ] Mode switching is seamless (<100ms)
- [ ] Mode state persists across sessions
- [ ] Modes can be configured/customized by user
- [ ] At least 3 modes implemented (matching TypeScript version)

### Scenario 5: UI Integration

**GIVEN** claudemem-rust plugin is active
**WHEN** user interacts with Claude Code interface
**THEN** plugin provides:
- Memory status indicator
- Quick access buttons (save memory, search, timeline)
- Contextual memory suggestions
- Memory visualization components

**Acceptance Tests**:
- [ ] Memory count displays in status bar
- [ ] Quick action buttons accessible from toolbar
- [ ] Contextual suggestions appear based on current context
- [ ] Memory timeline visualization renders correctly
- [ ] UI components respond to store changes in real-time
- [ ] UI doesn't degrade Claude Code performance

### Scenario 6: MCP Integration Enhancement

**GIVEN** claudemem-rust plugin is installed
**WHEN** Claude Code communicates via MCP protocol
**THEN** integration provides:
- Seamless tool discovery and invocation
- Resource streaming for large datasets
- Prompt template integration
- Bi-directional communication (hooks ↔ MCP)

**Acceptance Tests**:
- [ ] All MCP tools discoverable without manual configuration
- [ ] Large datasets stream efficiently (chunking support)
- [ ] Prompt templates integrate with Claude Code's prompt system
- [ ] Hooks can trigger MCP tool calls
- [ ] MCP server can invoke plugin commands
- [ ] Connection recovery after disconnect/reconnect

### Scenario 7: Configuration and Customization

**GIVEN** claudemem-rust plugin is installed
**WHEN** user wants to customize behavior
**THEN** configuration system provides:
- YAML/TOML configuration files
- Environment variable overrides
- CLI flags for common settings
- Runtime configuration reload
- Sensible defaults (works out-of-the-box)

**Acceptance Tests**:
- [ ] `~/.claudemem/config.yml` loaded automatically
- [ ] Environment variables override config file settings
- [ ] CLI flags take precedence over all other sources
- [ ] Configuration changes apply without restart (SIGHUP)
- [ ] Invalid configuration produces clear error messages
- [ ] Default configuration works for 80% of users

### Scenario 8: Migration from TypeScript

**GIVEN** user has existing TypeScript claude-mem installation
**WHEN** they migrate to Rust claudemem-rust
**THEN** migration process provides:
- Automatic data store migration (memvid format compatible)
- Configuration migration (TS config → Rust config)
- Plugin compatibility layer (TS commands → Rust commands)
- Rollback capability if migration fails

**Acceptance Tests**:
- [ ] Existing `store.cmem` files open without conversion
- [ ] TS `.mcp.json` settings migrate to Rust config
- [ ] Old slash commands redirect to new equivalents
- [ ] Migration script validates success before cleanup
- [ ] Rollback script restores TS version if needed
- [ ] Migration time <30s for 10K memories

## Input/Output Examples

### Example 1: Custom Command Invocation

**Input** (user types in Claude Code):
```
/mem-do "analyze the performance bottleneck in api.rs"
```

**Output** (plugin response):
```json
{
  "status": "success",
  "action": "do",
  "memory_id": "mem-1234567890-abcd",
  "result": {
    "summary": "Performance analysis of api.rs completed",
    "bottlenecks": ["Database query N+1", "Missing connection pooling"],
    "recommendations": ["Add batch queries", "Configure connection pool"]
  },
  "timeline": [
    {"timestamp": "2026-02-08T10:30:00Z", "event": "command_invoked"},
    {"timestamp": "2026-02-08T10:30:05Z", "event": "analysis_complete"}
  ]
}
```

### Example 2: Hook Trigger

**Input** (Claude Code event):
```json
{
  "event_type": "session_end",
  "session_id": "sess-xyz",
  "duration": 1800,
  "messages_count": 45
}
```

**Output** (hook action):
```json
{
  "hook": "session_end",
  "action": "generate_summary",
  "memory_created": {
    "id": "mem-9876543210-efgh",
    "type": "session_summary",
    "content": "Session focused on API performance optimization...",
    "tags": ["session", "performance", "api"]
  },
  "duration_ms": 234
}
```

### Example 3: Mode Activation

**Input** (user activates mode):
```
/mode brainstorming "How can we improve database performance?"
```

**Output** (mode response):
```json
{
  "mode": "brainstorming",
  "system_prompt": "You are in brainstorming mode. Explore multiple possibilities...",
  "tools": ["ideate", "expand", "compare"],
  "memory_context": {
    "related_memories": 5,
    "recent_context": "Database optimization work from past 3 sessions"
  },
  "output": "Exploring database performance improvements:\n1. Query optimization...\n2. Indexing strategies...\n3. Caching layers..."
}
```

## Edge Cases and Error Conditions

### Edge Case 1: Store Corruption
**Condition**: `store.cmem` file is corrupted or truncated
**Behavior**:
- Plugin detects corruption on load
- Attempts automatic recovery using WAL
- If recovery fails, creates new store with timestamped backup
- Notifies user with clear error message and recovery steps
- Plugin continues in degraded mode (read-only if possible)

### Edge Case 2: MCP Server Disconnect
**Condition**: MCP server crashes or network fails
**Behavior**:
- Plugin detects disconnect within 5 seconds
- Queues pending operations locally
- Attempts automatic reconnection with exponential backoff
- Restores operation when server returns
- Shows connection status in UI (red/green indicator)

### Edge Case 3: Concurrent Access
**Condition**: Multiple Claude Code instances access same store
**Behavior**:
- First instance obtains write lock
- Subsequent instances open in read-only mode
- Read-only instances show warning: "Opened in read-only mode"
- User can explicitly override with `--force-write` flag
- Store uses file locking to prevent corruption

### Edge Case 4: Memory Exhaustion
**Condition**: Store grows beyond available memory
**Behavior**:
- Plugin monitors memory usage during operations
- Switches to streaming mode for large datasets
- Paginates results with configurable page size
- Warns user when approaching memory limits
- Provides recommendations (archive old memories, increase pagination)

### Edge Case 5: Hook Failure Cascade
**Condition**: One hook fails repeatedly
**Behavior**:
- Failed hook is disabled automatically after 3 consecutive failures
- Error logged with stack trace
- Other hooks continue normally
- User notified of disabled hook
- Hook can be re-enabled via configuration or command

### Edge Case 6: Configuration Schema Mismatch
**Condition**: User provides config file with outdated schema
**Behavior**:
- Plugin validates config on load
- Shows clear error: "Invalid config: field 'old_field' deprecated, use 'new_field'"
- Provides migration command: `claudemem migrate-config`
- Continues with default config if migration declined
- Documents schema changes in CHANGELOG

### Edge Case 7: Unicode and Internationalization
**Condition**: User stores memories with non-ASCII characters
**Behavior**:
- Plugin handles UTF-8 correctly throughout
- Search works with Unicode characters
- Filenames with Unicode characters supported
- Error messages in user's locale if translation available
- Falls back to English for unsupported locales

## Non-Functional Requirements

### Performance
- **Command execution**: <100ms (p95) for local operations
- **Hook overhead**: <50ms (p95) per hook
- **Mode switch**: <100ms for mode activation
- **Startup**: Plugin loads in <200ms after Claude Code start
- **Memory**: Plugin adds <50MB RSS to Claude Code memory
- **Search**: Full-text search <10ms for 10K memories

### Security
- **Store encryption**: Optional support for encrypted stores (AES-256)
- **Sandboxing**: Plugin runs with least privileges necessary
- **Input validation**: All user inputs validated before processing
- **Dependency audit**: Zero high-severity vulnerabilities in dependencies
- **Data privacy**: No telemetry or data transmission without explicit consent

### Reliability
- **Crash rate**: <0.1% of sessions (plugin-induced crashes)
- **Data loss**: Zero data loss scenarios (atomic writes, WAL)
- **Recovery**: Automatic recovery from 99% of failure scenarios
- **Backward compatibility**: v0.1.0 can read stores from v0.1.x
- **Forward compatibility**: Graceful degradation with newer store formats

### Maintainability
- **Code coverage**: >90% test coverage for plugin code
- **Documentation**: Every public API documented with examples
- **Architecture**: Clear separation of concerns (plugin/MCP/store)
- **Extensibility**: Adding new commands/hooks/modes requires <50 lines of code
- **Debugging**: Comprehensive logging with configurable levels

### Usability
- **Learning curve**: User can install and use in <5 minutes
- **Error messages**: Clear, actionable error messages in 80% of cases
- **Documentation**: Complete user guide with troubleshooting section
- **Defaults**: Sensible defaults work for 80% of users
- **Feedback**: User can see what the plugin is doing (progress indicators)

## Out of Scope

This specification does NOT cover:

1. **Claude Code core modifications**: Plugin works with unmodified Claude Code
2. **Alternative plugin formats**: Focus on Claude Code's official plugin API
3. **Cloud synchronization**: Local-first, sync is future work
4. **Multi-user support**: Single-user, single-machine focus
5. **Real-time collaboration**: Session isolation, no cross-session features
6. **Advanced AI features**: Memory compression, semantic search are in-scope, but AGI-style features are out
7. **Mobile platforms**: Desktop Claude Code only
8. **Alternative backends**: Store engine is fixed (Memvid format)

## Research Requirements

### Phase 1: Architecture Research (Week 1)
1. **Claude Code Plugin API Documentation**
   - Official Claude Code plugin documentation
   - Plugin lifecycle and initialization
   - Command registration and invocation
   - Hook system and event types
   - Mode system and customization

2. **TypeScript claude-mem Analysis**
   - Deep dive into existing plugin commands
   - Hook implementation patterns
   - Mode configuration and behaviors
   - UI component architecture
   - Integration script patterns

3. **Rust Integration Patterns**
   - Research existing Rust plugins for Claude Code (if any)
   - FFI boundaries between Rust and TypeScript
   - Inter-process communication patterns
   - Shared state management
   - Resource cleanup and lifecycle

### Phase 2: Design Phase (Week 2)
1. **Architecture Design**
   - Rust plugin crate structure
   - Command registration system
   - Hook framework
   - Mode management
   - Configuration system

2. **Interface Design**
   - Plugin API (what Claude Code sees)
   - Command interface (argument parsing, execution)
   - Hook interface (event handling, filtering)
   - Mode interface (activation, deactivation, state)

3. **Integration Design**
   - How plugin wraps existing MCP server
   - How commands trigger MCP tools
   - How hooks call MCP resources
   - How modes use MCP prompts

### Phase 3: Implementation Planning (Week 3)
1. **Component Breakdown**
   - Command crate: claudemem-commands
   - Hook crate: claudemem-hooks
   - Mode crate: claudemem-modes
   - UI bridge: claudemem-ui-bridge
   - Plugin orchestrator: claudemem-plugin

2. **Dependency Mapping**
   - Which crates depend on existing claudemem crates
   - External dependencies for plugin functionality
   - Claude Code SDK if available

3. **Test Strategy**
   - Unit tests for each component
   - Integration tests for plugin lifecycle
   - E2E tests with Claude Code (mocked or real)
   - Performance benchmarks

## Implementation Roadmap

### Milestone 1: Foundation (P0)
- [ ] Create claudemem-plugin crate
- [ ] Implement plugin registration and initialization
- [ ] Create marketplace.json and metadata
- [ ] Implement basic configuration system
- [ ] Add plugin lifecycle management (install, start, stop, uninstall)

### Milestone 2: Commands (P0)
- [ ] Implement command framework (parsing, routing, execution)
- [ ] Port `/mem-do` command from TypeScript
- [ ] Port `/mem-make-plan` command from TypeScript
- [ ] Implement command help system
- [ ] Add command autocomplete integration

### Milestone 3: Hooks (P1)
- [ ] Implement hook framework (registration, triggering, chaining)
- [ ] Port session lifecycle hooks (start, end)
- [ ] Port code operation hooks (edit, save, delete)
- [ ] Add hook performance monitoring
- [ ] Implement hook error handling and recovery

### Milestone 4: Modes (P1)
- [ ] Implement mode framework (activation, state, prompts)
- [ ] Port brainstorming mode
- [ ] Port introspection mode
- [ ] Implement mode customization system
- [ ] Add mode switching UI integration

### Milestone 5: UI Integration (P2)
- [ ] Implement status bar integration
- [ ] Add quick action buttons
- [ ] Implement contextual suggestions
- [ ] Create memory timeline visualization
- [ ] Add performance monitoring UI

### Milestone 6: Migration and Polish (P0)
- [ ] Implement TypeScript → Rust migration script
- [ ] Add comprehensive documentation
- [ ] Performance optimization and profiling
- [ ] Security audit and hardening
- [ ] Beta testing and feedback iteration

## Success Metrics

### Quantitative Metrics
- **Feature parity**: 100% of TypeScript claude-mem plugin features implemented
- **Performance**: 2x faster than TypeScript version (plugin-level operations)
- **Memory**: 50% less memory than TypeScript version
- **Reliability**: <0.1% crash rate (vs ~1% for TypeScript)
- **Adoption**: 50+ active users within 1 month of release

### Qualitative Metrics
- **User satisfaction**: 4.5/5 star rating in marketplace
- **Migration success**: 90% of TypeScript users successfully migrate
- **Documentation**: Complete user guide with <5 support tickets/month
- **Community**: Active Discord/GitHub Discussions engagement

## Risks and Mitigations

### Risk 1: Claude Code Plugin API Immaturity
**Probability**: High
**Impact**: High
**Mitigation**:
- Research heavily before implementation
- Build abstraction layer for future API changes
- Contribute to Claude Code plugin documentation
- Have fallback plans if API lacks needed features

### Risk 2: Rust-TypeScript Integration Complexity
**Probability**: Medium
**Impact**: High
**Mitigation**:
- Minimize FFI boundaries (prefer pure Rust where possible)
- Use well-tested FFI libraries (neon, napi-rs)
- Comprehensive integration testing
- Consider pure-Rust Claude Code if TypeScript proves limiting

### Risk 3: Performance Overhead of Plugin Layer
**Probability**: Medium
**Impact**: Medium
**Mitigation**:
- Benchmark early and often
- Profile hook execution for hot paths
- Use async/zero-copy where possible
- Provide performance monitoring tools

### Risk 4: Limited Community Examples
**Probability**: High
**Impact**: Medium
**Mitigation**:
- Document our implementation extensively
- Create reference implementation
- Share learnings with community
- Contribute to Claude Code plugin examples

## Dependencies

### External Dependencies
- Claude Code (desktop application)
- Claude Code Plugin API (official SDK if available)
- Rust toolchain (stable 1.70+)
- Node.js/Bun (for FFI bridge if needed)

### Internal Dependencies (Existing Crates)
- claudemem-core (types and storage)
- claudemem-mcp (MCP server)
- claudemem-store (storage engine)
- claudemem-cli (command utilities)

### New Crates to Create
- claudemem-plugin (main plugin orchestrator)
- claudemem-commands (slash command framework)
- claudemem-hooks (runtime hook system)
- claudemem-modes (custom mode manager)
- claudemem-ui-bridge (UI integration layer)

## Timeline Estimate

- **Phase 1: Research**: 1 week (parallel with other work)
- **Phase 2: Design**: 1 week (can overlap with research)
- **Milestone 1**: 1 week
- **Milestone 2**: 2 weeks
- **Milestone 3**: 2 weeks
- **Milestone 4**: 2 weeks
- **Milestone 5**: 2 weeks
- **Milestone 6**: 2 weeks

**Total**: ~12 weeks from start to production-ready plugin

**Critical Path**: Research → Foundation → Commands → Hooks → Modes → Migration

**Parallelization Opportunities**:
- Commands and Hooks can be developed in parallel after Foundation
- UI Integration can start once Commands are complete
- Documentation can be written throughout

## Open Questions

1. **Claude Code Plugin API**: Does an official plugin SDK exist, or are we reverse-engineering from TypeScript examples?
2. **FFI vs Process**: Should the plugin be a native Rust library loaded via FFI, or a separate process communicating via IPC?
3. **Command Discovery**: How does Claude Code discover and register custom slash commands from plugins?
4. **Hook Registration**: What's the mechanism for registering runtime hooks? Is it documented or reverse-engineered?
5. **Mode Customization**: How do we define custom modes with their own system prompts and behaviors?
6. **UI Extension**: What UI extension points does Claude Code provide? Status bar? Toolbar? Context menus?
7. **Performance Budget**: What's the acceptable performance overhead for a plugin? 50ms? 100ms?
8. **Sandboxing**: Does Claude Code sandbox plugins? What security restrictions exist?

## Next Steps

1. **Immediate** (This iteration):
   - Research Claude Code plugin documentation and examples
   - Analyze TypeScript claude-mem plugin architecture in depth
   - Document findings in `.ralph/agent/claude-code-plugin-research.md`
   - Create detailed component design for each new crate

2. **Short-term** (Next 1-2 weeks):
   - Answer open questions above
   - Finalize architecture and interface designs
   - Set up development environment for plugin development
   - Create prototype of command framework

3. **Medium-term** (Next 1-2 months):
   - Implement Milestones 1-3
   - Begin user testing with alpha users
   - Iterate based on feedback

4. **Long-term** (2-3 months):
   - Complete all milestones
   - Comprehensive beta testing
   - Production release

## Appendix

### A. TypeScript Plugin Commands Reference

Document all TypeScript claude-mem commands with their implementations:
- `/mem-do`: Execute action with memory context
- `/mem-make-plan`: Create structured plans
- Other discovered commands

### B. TypeScript Hooks Reference

Document all hooks in TypeScript version:
- `session_start`: Triggered when Claude Code session starts
- `session_end`: Triggered when Claude Code session ends
- `code_edit`: Triggered when code is edited
- `file_save`: Triggered when file is saved
- Other discovered hooks

### C. TypeScript Modes Reference

Document all modes in TypeScript version:
- `brainstorming`: Exploratory ideation mode
- `introspection`: Self-reflection mode
- Other discovered modes

### D. Claude Code Plugin API Documentation

Links and references to official Claude Code plugin documentation (if available).

### E. Migration Guide

Draft guide for migrating from TypeScript claude-mem to Rust claudemem-rust plugin.

---

**Spec Status**: 🟢 Ready for Implementation
**Confidence Score**: 75/100 (confidence decreases as we explore unknown Claude Code plugin API)
**Next Review**: After Phase 1 research completes
**Event to Emit**: `spec.ready`
