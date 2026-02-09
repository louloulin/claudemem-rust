# Specification: Claude Code Plugin Slash Commands

## Summary
Implement two slash commands (`/do` and `/make-plan`) for the claudemem-rust Claude Code plugin that enable orchestrator-style workflows with subagent delegation and plan execution.

## Given
- Rust claudemem implementation has:
  - Working MCP server with 4 tools, 2 resources, 4 prompts
  - Basic hooks (Setup, SessionStart, PostToolUse, Stop)
  - CLI binary with setup/start/observation/summarize commands
  - HTTP daemon running on port 37778
  - Storage system for memories, observations, and sessions
- TypeScript claude-mem has working `/do` and `/make-plan` commands
- Plugin directory structure exists at `.claude-plugin/`
- Commands should be defined as markdown files with YAML frontmatter

## When
User wants to execute structured plans or create implementation plans using Claude Code's slash command interface

## Then

### AC1: Command Discovery
- **Given**: Plugin is installed and enabled in Claude Code
- **When**: User types `/` in Claude Code
- **Then**:
  - `/do` appears in command list with hint "[task or plan reference]"
  - `/make-plan` appears in command list
  - Both commands show descriptions from frontmatter

### AC2: /do Command Execution
- **Given**: User invokes `/do implement user authentication`
- **When**: Claude Code processes the command
- **Then**:
  - Command markdown content is loaded as system prompt
  - `$ARGUMENTS` is replaced with "implement user authentication"
  - Claude acts as ORCHESTRATOR per the prompt
  - Claude deploys subagents for each phase
  - Each subagent executes independently and reports back
  - Orchestrator verifies completion before proceeding

### AC3: /do Command Structure
- **Given**: `.claude-plugin/commands/do.md` file exists
- **When**: File is read
- **Then**:
  - Contains YAML frontmatter with:
    - `description`: "Execute a plan using subagents for implementation"
    - `argument-hint`: "[task or plan reference]"
  - Markdown body defines ORCHESTRATOR role
  - Includes execution protocol sections
  - Specifies verification phases
  - Lists failure modes to prevent

### AC4: /make-plan Command
- **Given**: User invokes `/make-plan add user authentication`
- **When**: Claude Code processes the command
- **Then**:
  - Command markdown content is loaded as system prompt
  - `$ARGUMENTS` is replaced with "add user authentication"
  - Claude creates structured implementation plan
  - Plan includes phases, tasks, and verification steps
  - Plan is output in markdown format

### AC5: /make-plan Command Structure
- **Given**: `.claude-plugin/commands/make-plan.md` file exists
- **When**: File is read
- **Then**:
  - Contains YAML frontmatter with:
    - `description`: "Create a structured implementation plan"
    - `argument-hint`: "[feature or task description]"
  - Markdown body defines planning methodology
  - Includes plan template sections
  - Specifies acceptance criteria format
  - Defines task breakdown approach

### AC6: Command File Organization
- **Given**: Plugin is installed
- **When**: File system is examined
- **Then**:
  - `.claude-plugin/commands/do.md` exists
  - `.claude-plugin/commands/make-plan.md` exists
  - Both files are readable (644 permissions)
  - Both files have valid YAML frontmatter
  - Both files have markdown body content

### AC7: Integration with Storage
- **Given**: User executes `/do` command
- **When**: Subagents complete work
- **Then**:
  - Orchestrator can save plan to storage via MCP tools
  - Plan is persisted as Memory with type "plan"
  - Plan can be retrieved later via `/do` with reference
  - Plan execution status is trackable

## Input/Output Examples

### Example 1: /do Command Execution
**Input**:
```
User: /do implement JWT authentication
```

**System Prompt Loaded**:
```markdown
---
description: "Execute a plan using subagents for implementation"
argument-hint: "[task or plan reference]"
---

You are an ORCHESTRATOR.

Primary instruction: deploy subagents to execute *all* work for implement JWT authentication.
Do not do the work yourself except to coordinate, route context, and verify that each subagent completed its assigned checklist.

[... rest of orchestrator prompt ...]
```

**Expected Behavior**:
1. Claude assigns orchestrator role
2. Breaks down "implement JWT authentication" into phases
3. Deploys subagent for Phase 1 (e.g., "Setup auth dependencies")
4. Verifies Phase 1 completion with evidence
5. Deploys subagent for Phase 2 (e.g., "Implement login endpoint")
6. Continues until all phases complete
7. Commits each verified phase

### Example 2: /make-plan Command
**Input**:
```
User: /make-plan add JWT authentication to the API
```

**Output**:
```markdown
# Implementation Plan: JWT Authentication

## Overview
Add JWT-based authentication to protect API endpoints

## Phases

### Phase 1: Dependencies and Setup
- [ ] Install JWT library (jsonwebtoken)
- [ ] Generate secret key configuration
- [ ] Create auth module structure

### Phase 2: Token Generation
- [ ] Implement sign() function for JWT creation
- [ ] Add user claims payload structure
- [ ] Create token expiration logic

### Phase 3: Middleware Implementation
- [ ] Build auth middleware for Express
- [ ] Add token verification logic
- [ ] Handle expired/invalid tokens

### Phase 4: Route Protection
- [ ] Apply middleware to protected routes
- [ ] Add login endpoint (public)
- [ ] Test token flow end-to-end

## Verification Criteria
- [ ] Valid token grants access to protected routes
- [ ] Invalid/expired tokens return 401
- [ ] Login endpoint returns valid JWT
- [ ] All tests pass

## Estimated Complexity
- Time: 2-3 hours
- Files to modify: 5-7
- New files: 3
```

## Edge Cases and Error Conditions

### EC1: Missing Arguments
- **Condition**: User invokes `/do` or `/make-plan` without arguments
- **Expected Behavior**: Claude asks for clarification on what to plan/execute
- **Error Message**: None - natural language prompt handles this

### EC2: Invalid Plan Reference
- **Condition**: User invokes `/do plan-123` but plan doesn't exist
- **Expected Behavior**:
  - Orchestrator searches storage for plan
  - If not found, asks user to clarify or create plan first
- **Error Message**: "Plan 'plan-123' not found. Would you like to create it with /make-plan?"

### EC3: Subagent Failure
- **Condition**: Subagent fails to complete assigned task
- **Expected Behavior**:
  - Orchestrator detects failure (no evidence/checklist items)
  - Orchestrator deploys new subagent with corrected approach
  - Orchestrator logs failure for transparency
- **Error Message**: None - orchestrator handles internally

### EC4: Storage Unavailable
- **Condition**: Daemon not running when command tries to save plan
- **Expected Behavior**:
  - Command still executes (plan created in chat)
  - Warning message displayed: "Unable to save plan to storage - daemon unavailable"
  - Plan remains in conversation context only
- **Error Message**: "Warning: Could not persist plan to claudemem storage"

### EC5: Malformed Frontmatter
- **Condition**: YAML frontmatter has syntax errors
- **Expected Behavior**:
  - Claude Code fails to load command
  - Command doesn't appear in `/` menu
  - Error logged to Claude Code logs
- **Error Message**: "Failed to parse command frontmatter: [YAML error details]"

### EC6: File Permission Errors
- **Condition**: Command files not readable (wrong permissions)
- **Expected Behavior**:
  - Claude Code skips the command
  - Command doesn't appear in `/` menu
  - Warning in logs
- **Error Message**: "Cannot read command file: [path] - permission denied"

## Non-Functional Requirements

### Performance
- Command files must load in <100ms
- Frontmatter parsing must complete in <50ms
- No blocking I/O during command loading

### Security
- Command files should be writable only by plugin owner (644 permissions)
- No arbitrary code execution in command definitions
- Input arguments properly escaped when passed to subagents

### Maintainability
- Command prompts must be in markdown for easy editing
- Clear separation between frontmatter and prompt body
- Version control friendly (plain text files)

### Usability
- Descriptions must be clear and concise
- Argument hints should guide user input
- Prompts should include examples where helpful

## Out of Scope

### NOT Implementing in This Spec
- Custom command execution engine (use Claude Code's built-in)
- Plan persistence format (deferred to storage layer)
- Subagent spawning mechanism (Claude Code handles this)
- Plan versioning or history (future enhancement)
- Plan sharing between users (future enhancement)
- Interactive plan editing (future enhancement)
- Plan templates or presets (future enhancement)

### Assumptions
- Claude Code handles command discovery and routing
- Claude Code handles subagent spawning and lifecycle
- Claude Code provides `$ARGUMENTS` variable substitution
- Storage system is operational (daemon running)
- MCP tools are available for plan persistence

## Implementation Tasks

1. **Create command directory structure**
   - Create `.claude-plugin/commands/` directory
   - Set appropriate permissions (755)

2. **Implement /do command**
   - Create `do.md` file
   - Add YAML frontmatter (description, argument-hint)
   - Port orchestrator prompt from TypeScript version
   - Test command discovery in Claude Code

3. **Implement /make-plan command**
   - Create `make-plan.md` file
   - Add YAML frontmatter
   - Create planning methodology prompt
   - Test command discovery in Claude Code

4. **Test integration**
   - Install plugin in Claude Code
   - Verify commands appear in `/` menu
   - Execute `/make-plan` with sample task
   - Execute `/do` with created plan
   - Verify subagent orchestration works

5. **Document usage**
   - Update INSTALL.md with command examples
   - Add troubleshooting section for commands
   - Update CLAUDE.md with command reference

## Acceptance Test Plan

### Test 1: Command Discovery
```bash
# Setup
cd /path/to/claudemem-rust
ls -la .claude-plugin/commands/do.md
ls -la .claude-plugin/commands/make-plan.md

# Expected
# Both files exist with 644 permissions
```

### Test 2: Frontmatter Validation
```bash
# Parse YAML frontmatter
python3 -c "
import yaml
import re

for cmd in ['do', 'make-plan']:
    with open(f'.claude-plugin/commands/{cmd}.md') as f:
        content = f.read()
        match = re.match(r'^---\n(.*?)\n---', content, re.DOTALL)
        if match:
            frontmatter = yaml.safe_load(match.group(1))
            print(f'{cmd}: {frontmatter}')
        else:
            print(f'{cmd}: NO FRONTMATTER')
"

# Expected
# do: {'description': 'Execute a plan using subagents for implementation', 'argument-hint': '[task or plan reference]'}
# make-plan: {'description': 'Create a structured implementation plan', 'argument-hint': '[feature or task description]'}
```

### Test 3: Command Execution (Manual)
```
1. Open Claude Code
2. Ensure plugin is installed
3. Type `/` and verify /do and /make-plan appear
4. Execute `/make-plan test command`
5. Verify plan is generated
6. Execute `/do test command`
7. Verify orchestrator workflow starts
```

## References

- TypeScript implementation: `../claude-mem/plugin/commands/do.md`
- TypeScript implementation: `../claude-mem/plugin/commands/make-plan.md`
- Claude Code plugin docs: https://code.claude.com/docs/en/plugins-reference
- Command frontmatter spec: https://code.claude.com/docs/en/commands-guide
