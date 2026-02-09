# Specification: Claude Code Plugin Modes System

## Summary
Implement a modes system for the claudemem-rust Claude Code plugin that provides custom observation types and categorized concepts for software development workflows.

## Given
- Rust claudemem implementation has working MCP server and storage
- Plugin directory structure exists at `.claude-plugin/`
- TypeScript claude-mem has 30 modes including code-specific modes
- Modes should be defined as JSON files with specific schema

## When
User activates a mode in Claude Code to categorize their work and get suggested tags/concepts

## Then

### AC1: Mode Discovery
- **Given**: Plugin is installed and enabled
- **When**: User opens mode selector in Claude Code
- **Then**:
  - "Code Development" mode appears in mode list
  - Mode shows description: "Software development and engineering work"
  - Mode can be activated by selection

### AC2: Mode Structure
- **Given**: `.claude-plugin/modes/code.json` file exists
- **When**: File is read
- **Then**:
  - Contains valid JSON with required fields:
    - `name`: "Code Development"
    - `description`: "Software development and engineering work"
    - `version`: "1.0.0"
  - Contains `observation_types` array with 6+ types
  - Contains `observation_concepts` array with 20+ concepts
  - Each observation type has: id, label, description, emoji, work_emoji

### AC3: Observation Types
- **Given**: User activates "Code Development" mode
- **When**: User creates a memory or observation
- **Then**:
  - Suggested observation types include:
    - Bug Fix (🔴) - Something was broken, now fixed
    - Feature (🟣) - New capability or functionality added
    - Refactor (🔄) - Code restructured, behavior unchanged
    - Change (✅) - Generic modification
    - Discovery (🔵) - Learning about existing system
    - Decision (⚖️) - Architectural/design choice with rationale

### AC4: Observation Concepts
- **Given**: User tags an observation in "Code Development" mode
- **When**: User types in tag field
- **Then**:
  - Suggested concepts include domain-specific categories:
    - authentication
    - authorization
    - database
    - api
    - testing
    - deployment
    - (and 15+ more)

### AC5: Mode Persistence
- **Given**: User selects "Code Development" mode
- **When**: Session starts or mode changes
- **Then**:
  - Mode selection is stored in session metadata
  - Observation types and concepts are loaded for the mode
  - Tag suggestions are filtered by active mode's concepts

## Input/Output Examples

### Example 1: Mode File Structure
**File**: `.claude-plugin/modes/code.json`
```json
{
  "name": "Code Development",
  "description": "Software development and engineering work",
  "version": "1.0.0",
  "observation_types": [
    {
      "id": "bugfix",
      "label": "Bug Fix",
      "description": "Something was broken, now fixed",
      "emoji": "🔴",
      "work_emoji": "🛠️"
    },
    {
      "id": "feature",
      "label": "Feature",
      "description": "New capability or functionality added",
      "emoji": "🟣",
      "work_emoji": "🛠️"
    }
  ],
  "observation_concepts": [
    {
      "id": "authentication",
      "label": "Authentication",
      "description": "User identity verification and login"
    },
    {
      "id": "database",
      "label": "Database",
      "description": "Data persistence and queries"
    }
  ]
}
```

### Example 2: Usage in Claude Code
**User Flow**:
1. User selects "Code Development" mode from mode menu
2. User creates memory: "Fixed authentication bug"
3. Claude Code suggests observation type: "Bug Fix (🔴)"
4. User types "auth" in tag field
5. Claude Code suggests: "authentication", "authorization", "oauth"
6. User selects "authentication"
7. Memory is saved with type="bugfix", tags=["authentication"]

## Edge Cases and Error Conditions

### EC1: Invalid JSON
- **Condition**: Mode file has syntax errors
- **Expected Behavior**:
  - Claude Code fails to load mode
  - Mode doesn't appear in mode selector
  - Error logged to Claude Code logs
- **Error Message**: "Failed to parse mode file: [path] - JSON syntax error at line X"

### EC2: Missing Required Fields
- **Condition**: Mode file missing `name` or `observation_types`
- **Expected Behavior**:
  - Mode fails validation
  - Mode doesn't appear in mode selector
  - Validation error logged
- **Error Message**: "Mode validation failed: missing required field 'name'"

### EC3: Duplicate IDs
- **Condition**: Observation type or concept has duplicate ID
- **Expected Behavior**:
  - Last occurrence wins
  - Warning logged but mode still loads
- **Error Message**: "Warning: duplicate observation type ID 'bugfix' in mode 'Code Development'"

### EC4: Empty Arrays
- **Condition**: `observation_types` or `observation_concepts` is empty
- **Expected Behavior**:
  - Mode loads but shows warning
  - No suggestions shown for that category
- **Error Message**: "Warning: mode 'Code Development' has no observation types defined"

### EC5: File Not Readable
- **Condition**: Mode file has wrong permissions
- **Expected Behavior**:
  - Mode doesn't appear in mode selector
  - Permission error logged
- **Error Message**: "Cannot read mode file: [path] - permission denied"

## Non-Functional Requirements

### Performance
- Mode files must load in <100ms
- JSON parsing must complete in <50ms
- Tag suggestions must appear in <200ms after typing starts

### Maintainability
- Mode files must be valid JSON
- Schema must be versioned
- Clear separation between types and concepts

### Usability
- Observation type emojis must be visually distinct
- Descriptions must be clear and concise
- Concepts should cover common software development domains

### Extensibility
- New modes can be added by creating new JSON files
- Existing modes can be enhanced by adding concepts
- Mode schema supports future fields

## Out of Scope

### NOT Implementing in This Spec
- Language-specific modes (code--fr, code--es, etc.) - defer to i18n
- Email investigation mode - different domain, lower priority
- Custom mode creation UI - users edit JSON directly
- Mode sharing/packaging - future enhancement
- Mode analytics or usage tracking - future enhancement
- Dynamic mode loading (all modes loaded at startup)

### Assumptions
- Claude Code handles mode discovery and loading
- Claude Code provides tag suggestion UI
- Mode switching doesn't require daemon restart
- Observation types are metadata only (no business logic)

## Implementation Tasks

1. **Create modes directory**
   - Create `.claude-plugin/modes/` directory
   - Set appropriate permissions (755)

2. **Implement code mode**
   - Create `code.json` file
   - Define 6 observation types (bugfix, feature, refactor, change, discovery, decision)
   - Define 20+ observation concepts covering software development domains
   - Test mode discovery in Claude Code

3. **Verify integration**
   - Install plugin in Claude Code
   - Verify mode appears in mode selector
   - Activate mode and create test observation
   - Verify type and concept suggestions work

4. **Document usage**
   - Update INSTALL.md with mode examples
   - Add custom mode creation guide
   - Update CLAUDE.md with mode reference

## Acceptance Test Plan

### Test 1: JSON Validation
```bash
# Validate JSON syntax
for mode in .claude-plugin/modes/*.json; do
    echo "Checking $mode"
    python3 -m json.tool "$mode" > /dev/null && echo "✓ Valid JSON" || echo "✗ Invalid JSON"
done
```

### Test 2: Schema Validation
```python
import json
import sys

def validate_mode(mode_path):
    with open(mode_path) as f:
        data = json.load(f)

    errors = []

    # Required fields
    if 'name' not in data:
        errors.append("Missing 'name' field")
    if 'observation_types' not in data:
        errors.append("Missing 'observation_types' field")
    if 'observation_concepts' not in data:
        errors.append("Missing 'observation_concepts' field")

    # Validate observation types
    if 'observation_types' in data:
        for i, ot in enumerate(data['observation_types']):
            if 'id' not in ot:
                errors.append(f"observation_types[{i}] missing 'id'")
            if 'label' not in ot:
                errors.append(f"observation_types[{i}] missing 'label'")
            if 'emoji' not in ot:
                errors.append(f"observation_types[{i}] missing 'emoji'")

    return errors

errors = validate_mode('.claude-plugin/modes/code.json')
if errors:
    for error in errors:
        print(f"✗ {error}")
    sys.exit(1)
else:
    print("✓ Schema validation passed")
```

### Test 3: Mode Discovery (Manual)
```
1. Open Claude Code
2. Ensure plugin is installed
3. Open mode selector
4. Verify "Code Development" appears
5. Select "Code Development" mode
6. Create a test memory
7. Verify observation type suggestions appear
8. Type "auth" in tag field
9. Verify concept suggestions appear
```

## References

- TypeScript implementation: `../claude-mem/plugin/modes/code.json`
- Claude Code plugin docs: https://code.claude.com/docs/en/modes-guide
- Mode schema reference: https://code.claude.com/docs/en/modes-schema
