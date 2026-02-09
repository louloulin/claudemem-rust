# Claude Code Plugin Gap Analysis & Implementation Plan

## Executive Summary

After comprehensive research and comparison with the TypeScript claude-mem implementation, I've identified the gaps between the current Rust implementation and a full-featured Claude Code plugin.

## Current Status (Rust claudemem)

### ✅ Completed (95%)
- **MCP Server**: 100% - 4 tools, 2 resources, 4 prompts
- **Storage**: 100% - Full persistence and retrieval
- **Basic Hooks**: 100% - Setup, SessionStart, PostToolUse, Stop
- **CLI**: 95% - Core commands working
- **Daemon**: 98% - HTTP server running
- **Documentation**: 100% - Comprehensive guides

### ❌ Missing (5% but critical for full plugin experience)
- **Slash Commands**: 0% - No `/do` or `/make-plan` commands
- **Modes**: 0% - No custom observation types or concepts
- **UI Components**: 0% - No HTML viewer
- **Advanced Hooks**: 50% - Missing UserPromptSubmit hook

## TypeScript vs Rust Feature Matrix

| Feature | TypeScript | Rust | Gap | Priority |
|---------|-----------|------|-----|----------|
| MCP Server | ✅ | ✅ | 0% | - |
| Storage | ✅ | ✅ | 0% | - |
| Basic Hooks | ✅ 4 hooks | ✅ 4 hooks | 0% | - |
| Slash Commands | ✅ 2 commands | ❌ 0 commands | 100% | P1 |
| Modes | ✅ 30 modes | ❌ 0 modes | 100% | P2 |
| UI Viewer | ✅ HTML+JS | ❌ None | 100% | P2 |
| Worker Service | ✅ Node.js | ❌ N/A | Different | P3 |
| Smart Install | ✅ Auto-setup | ❌ Manual | 100% | P3 |

## Implementation Plan

### Phase 1: Slash Commands (P1 - 1-2 days)
**Goal**: Add `/do` and `/make-plan` commands for orchestrator-style workflows

**Components**:
1. **Command Structure** (`.claude-plugin/commands/`)
   - `do.md` - Execute plans using subagents
   - `make-plan.md` - Create implementation plans

2. **Implementation Requirements**:
   - Create command definitions with frontmatter metadata
   - Provide orchestrator prompts for subagent deployment
   - Integrate with existing storage for plan persistence

**Files to Create**:
```
.claude-plugin/
  commands/
    do.md
    make-plan.md
```

**Specification**: See detailed spec below

### Phase 2: Modes System (P2 - 2-3 days)
**Goal**: Add custom observation types and categorized concepts

**Components**:
1. **Mode Structure** (`.claude-plugin/modes/`)
   - `code.json` - Software development mode
   - Email investigation mode (optional, lower priority)

2. **Implementation Requirements**:
   - Define observation types (bugfix, feature, refactor, etc.)
   - Define observation concepts (domain-specific categories)
   - Configure prompts and display settings

**Files to Create**:
```
.claude-plugin/
  modes/
    code.json
```

**Specification**: See detailed spec below

### Phase 3: UI Viewer (P2 - 3-5 days)
**Goal**: HTML viewer for memories, sessions, and summaries

**Components**:
1. **UI Structure** (`.claude-plugin/ui/`)
   - `viewer.html` - Main viewer application
   - `viewer-bundle.js` - Bundled JavaScript application
   - `assets/` - Icons and images

2. **Implementation Requirements**:
   - Serve static files through daemon
   - Create JavaScript client for daemon API
   - Implement timeline, search, and detail views
   - Bundle with webpack or similar

**Files to Create**:
```
.claude-plugin/
  ui/
    viewer.html
    viewer-bundle.js
    assets/
      icon-completed.svg
      icon-investigated.svg
      icon-learned.svg
      icon-next-steps.svg
```

**Specification**: See detailed spec below

### Phase 4: Enhanced Hooks (P3 - 1 day)
**Goal**: Add UserPromptSubmit hook for better context injection

**Components**:
1. **Hook Enhancement** (`.claude-plugin/hooks/hooks.json`)
   - Add UserPromptSubmit hook
   - Integrate with existing start hook

2. **Implementation Requirements**:
   - Create wrapper script for user message handling
   - Parse JSON input from stdin
   - Call claudemem-plugin CLI with appropriate arguments

**Files to Modify**:
```
.claude-plugin/
  hooks/
    hooks.json  # Add UserPromptSubmit
claudemem-plugin/
  src/
    commands/
      mod.rs  # Add user_message command
```

## Technical Architecture Decisions

### Decision 1: Separate Process Approach (90% confidence)
**Choice**: Maintain separate Rust binary approach, NOT FFI
**Rationale**:
- Matches TypeScript architecture (separate Node.js worker)
- Safer - process isolation prevents crashes
- Language-agnostic - Rust and TypeScript can coexist
- Standard pattern for Claude Code plugins
- Easier debugging and testing

**Alternative Rejected**: napi-rs/neon bindings
- Too complex for current needs
- Tight coupling between Rust and TypeScript
- Crash risk affects Claude Code directly

### Decision 2: Command Delegation (85% confidence)
**Choice**: Implement commands as prompts, not code
**Rationale**:
- Simpler implementation
- Easier to modify and test
- Aligns with Claude Code plugin conventions
- No additional build complexity

**Alternative Considered**: Custom Rust command execution
- Would require plugin protocol changes
- More complex maintenance
- Unclear performance benefit

### Decision 3: Minimal UI Implementation (70% confidence)
**Choice**: Start with basic HTML viewer, defer advanced features
**Rationale**:
- TypeScript viewer is ~250KB bundled
- Significant frontend engineering effort
- Core value is in storage/retrieval, not visualization
- Can iterate based on user feedback

**Alternative Considered**: Full TypeScript port
- 80+ KB source code to port
- Requires build toolchain setup
- Delay core plugin functionality

## Success Criteria

### Phase 1 Success
- [ ] `/do` command appears in Claude Code command menu
- [ ] `/do` can execute multi-step plans with subagent coordination
- [ ] `/make-plan` can create structured implementation plans
- [ ] Commands integrate with existing memory storage

### Phase 2 Success
- [ ] Modes appear in Claude Code mode selector
- [ ] Custom observation types are categorized with emojis
- [ ] Observation concepts are suggested during tagging
- [ ] Mode-specific prompts guide AI behavior

### Phase 3 Success
- [ ] Viewer accessible at http://localhost:37778/viewer
- [ ] Timeline view shows memories chronologically
- [ ] Search filters by type, tag, and content
- [ ] Detail view shows full memory content

### Phase 4 Success
- [ ] UserPromptSubmit hook captures all user messages
- [ ] Context injection works on session start
- [ ] Hook timeout handling prevents hangs
- [ ] Error messages are user-friendly

## Risk Assessment

### High Risk Areas
1. **UI Development** (Risk: High)
   - Frontend complexity underestimated
   - Build toolchain unfamiliarity
   - **Mitigation**: Start with minimal viable viewer, use simple vanilla JS

2. **Command Integration** (Risk: Medium)
   - Unclear protocol for command execution
   - Subagent orchestration complexity
   - **Mitigation**: Copy TypeScript prompts exactly initially, iterate later

### Low Risk Areas
1. **Modes System** (Risk: Low)
   - Well-defined JSON schema
   - No code execution required
   - Easy to test incrementally

2. **Hooks Enhancement** (Risk: Low)
   - Pattern already established
   - Minimal new code required
   - Straightforward JSON parsing

## Open Questions

1. **Q**: Should we port the entire TypeScript viewer or start minimal?
   **A**: Start minimal - basic timeline and search only

2. **Q**: Do we need all 30 language-specific modes from TypeScript?
   **A**: No - start with English-only `code.json`, add i18n later if needed

3. **Q**: Should commands persist plans to storage?
   **A**: Yes - integrate with existing Memory API for plan tracking

## Next Steps

1. ✅ Research complete - understand plugin architecture
2. ⏳ Create detailed spec for Phase 1 (Slash Commands)
3. ⏳ Implement Phase 1 and test
4. ⏳ Create spec for Phase 2 (Modes)
5. ⏳ Implement Phase 2 and test
6. ⏳ Evaluate Phase 3 scope based on user feedback
7. ⏳ Implement Phase 4 (hooks enhancement)

## Sources

- [Claude Code Plugins README](https://github.com/anthropics/claude-code/blob/main/plugins/README.md)
- [Claude Plugins Official Directory](https://github.com/anthropics/claude-plugins-official)
- [Automate workflows with hooks](https://code.claude.com/docs/en/hooks-guide)
- [Plugins Reference](https://code.claude.com/docs/en/plugins-reference)
- [Awesome Claude Code](https://github.com/hesreallyhim/awesome-claude-code)
- [Claude Code Complete Guide](https://www.jitendrazaa.com/blog/ai/claude-code-complete-guide-2026-from-basics-to-advanced-mcp-2/)
