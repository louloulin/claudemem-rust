# Unified Session ID Management

## Problem

The original system had **three different Session ID systems** causing confusion and synchronization issues:

1. **content_session_id**: Claude Code's session ID
2. **memory_session_id**: SDK Agent's session ID
3. **session_db_id**: Database primary key ID

This led to:
- Complex resume logic
- Worker restart failures
- Message injection into wrong sessions
- Multiple locations requiring ID synchronization

## Solution

A **unified Session ID system** with external ID mapping for backward compatibility.

### Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    UnifiedSessionId                         │
│                    (Single Source of Truth)                 │
│                    Format: sess-{uuid}                      │
└─────────────────────────────────────────────────────────────┘
                           │
                           │ SessionIdManager maintains mappings
                           ▼
┌─────────────────────────────────────────────────────────────┐
│                    ExternalIdMappings                        │
│  - content_session_id (Claude Code)                         │
│  - memory_session_id (SDK Agent)                            │
│  - db_id (Database)                                          │
└─────────────────────────────────────────────────────────────┘
```

## Usage

### Basic Usage

```rust
use claudemem_core::{UnifiedSessionId, SessionIdManager};

#[tokio::main]
async fn main() {
    // Create manager
    let manager = SessionIdManager::new();

    // Create new session
    let session_id = manager.create_session().await;
    println!("Created session: {}", session_id);

    // Register external IDs
    manager.map_content_session(&session_id, "claude-code-123".to_string()).await;
    manager.map_memory_session(&session_id, "sdk-memory-456".to_string()).await;
    manager.map_database_id(&session_id, 789).await;

    // Lookup by external ID
    if let Some(found) = manager.get_from_content_id("claude-code-123").await {
        println!("Found session: {}", found);
    }

    // Get all external IDs
    if let Some(info) = manager.get_external_ids(&session_id).await {
        println!("Content ID: {:?}", info.content_session_id);
        println!("Memory ID: {:?}", info.memory_session_id);
        println!("DB ID: {:?}", info.db_id);
    }
}
```

### Session Creation

```rust
// Old way (three IDs)
let content_session_id = "claude-xxx";
let memory_session_id = Some("memory-yyy"); // Optional, may not exist
let db_id = 123;

// New way (single unified ID)
let unified_id = UnifiedSessionId::new();
// Format: "sess-{uuid}"

// Map external IDs when needed
manager.map_content_session(&unified_id, content_session_id.to_string()).await;
if let Some(mem_id) = memory_session_id {
    manager.map_memory_session(&unified_id, mem_id.to_string()).await;
}
manager.map_database_id(&unified_id, db_id).await;
```

### Resume Logic (Simplified)

```rust
// Old complex logic
fn should_resume(session: &Session) -> bool {
    let has_memory_id = session.memory_session_id.is_some();
    let is_continuation = session.last_prompt_number > 1;
    let worker_restarted = /* complex check */;

    has_memory_id && is_continuation && !worker_restarted
}

// New simplified logic
async fn should_resume(manager: &SessionIdManager, unified_id: &UnifiedSessionId) -> bool {
    // Just check if we have the session
    manager.get_external_ids(unified_id).await.is_some()
}
```

### Persistence

```rust
// Save to database
let session = Session {
    id: unified_id.into_string(), // Store as string
    project: "my-project".to_string(),
    user_prompt: "Hello".to_string(),
    ..Default::default()
};

// Store in database with integer ID
let db_id = db.insert_session(&session).await?;
manager.map_database_id(&unified_id, db_id).await;

// Load from database
let session = db.get_session(db_id).await?;
let unified_id = UnifiedSessionId::from_string(session.id)?;
manager.register_session(unified_id.clone()).await;
manager.map_database_id(&unified_id, db_id).await;
```

## Migration Guide

### For Existing Code

1. **Replace Session.id**:
```rust
// Before
let session = Session::new(project, prompt);
let session_id = session.id; // String

// After
let session_id = UnifiedSessionId::new();
let session = Session {
    id: session_id.clone().into_string(),
    // ...
};
```

2. **Remove memory_session_id field**:
```rust
// Before
pub struct Session {
    pub memory_session_id: Option<String>, // Remove this
}

// After
// Use SessionIdManager to track this mapping
```

3. **Update query logic**:
```rust
// Before
let session = sessions.iter().find(|s| s.memory_session_id == Some(mem_id));

// After
let session_id = manager.get_from_memory_id(&mem_id).await?;
```

## Benefits

1. ✅ **Single Source of Truth**: One UUID identifies a session
2. ✅ **Simplified Resume Logic**: No complex ID checks
3. ✅ **Better Error Handling**: Type-safe ID validation
4. ✅ **Easier Debugging**: Clear ID hierarchy
5. ✅ **Backward Compatible**: External ID mapping preserves compatibility

## Testing

```bash
# Run tests
cargo test --package claudemem-core --lib session_id

# Expected output
running 11 tests
test session_id::tests::test_unified_session_id_creation ... ok
test session_id::tests::test_session_id_manager_create ... ok
test session_id::tests::test_session_id_manager_mapping ... ok
test session_id::tests::test_session_id_manager_reverse_lookup ... ok
test session_id::tests::test_session_id_manager_remove ... ok
test session_id::tests::test_session_id_manager_multiple_sessions ... ok
test session_id::tests::test_unified_session_id_from_string ... ok
test session_id::tests::test_unified_session_id_invalid_format ... ok
test session_id::tests::test_unified_session_id_serialization ... ok
test session_id::tests::test_unified_session_id_display ... ok

test result: ok. 11 passed; 0 failed
```

## API Reference

### UnifiedSessionId

- `new()` - Generate new UUID-based session ID
- `from_string(s)` - Parse from storage format
- `as_str()` - Get string representation
- `into_string()` - Convert to owned string

### SessionIdManager

- `new()` - Create manager
- `create_session()` - Create new unified ID
- `register_session(id)` - Register existing session
- `map_content_session(id, content_id)` - Map Claude Code ID
- `map_memory_session(id, memory_id)` - Map SDK Agent ID
- `map_database_id(id, db_id)` - Map database ID
- `get_from_content_id(content_id)` - Lookup by Claude Code ID
- `get_from_memory_id(memory_id)` - Lookup by SDK Agent ID
- `get_from_db_id(db_id)` - Lookup by database ID
- `get_external_ids(id)` - Get all external IDs
- `remove_session(id)` - Remove session
- `get_all_sessions()` - List all sessions
- `session_count()` - Count active sessions

## Future Enhancements

1. **Persistence**: Save mappings to disk
2. **Expiration**: Auto-remove old sessions
3. **Metrics**: Track ID usage statistics
4. **Validation**: Stricter external ID format checks
