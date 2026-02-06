# Quick Start Guide

Get started with Claude-Mem Rust in 5 minutes.

## What You'll Learn

- How to create a memory store
- How to store observations
- How to search and retrieve memories
- How to integrate with Claude Code

## Prerequisites

- Rust 1.75+ installed
- 5 minutes of your time

Let's get started!

## Step 1: Create a Memory Store

A memory store (`.cmem` file) holds all your observations, summaries, and sessions.

```bash
cargo run -p claudemem-cli -- create my-project.cmem
```

**Output:**
```
✓ Created store: my-project.cmem
  Store ID: store-abc123
  Created: 2026-02-06T10:00:00Z
```

**What just happened?**
- Created a new `.cmem` file with embedded WAL
- Initialized search indices (Tantivy + HNSW)
- Set up session tracking

## Step 2: Store Your First Observation

Observations are the building blocks of memory. They represent events, tool uses, or messages.

```bash
cargo run -p claudemem-cli -- put my-project.cmem \
  --type tool_use \
  --content "Read src/main.rs to understand entry point" \
  --tags "rust,code-review"
```

**Output:**
```
✓ Stored observation: obs-xyz789
  Type: tool_use
  Timestamp: 2026-02-06T10:00:01Z
  Tags: rust, code-review
```

**What just happened?**
- Compressed and stored the observation
- Updated the write-ahead log (crash-safe)
- Indexed for full-text and vector search

## Step 3: Store More Data

Let's add a few more observations to build context.

```bash
# Add a decision
cargo run -p claudemem-cli -- put my-project.cmem \
  --type decision \
  --content "Chose Axum over Actix-web for better async performance" \
  --tags "architecture,decision"

# Add a user message
cargo run -p claudemem-cli -- put my-project.cmem \
  --type user_message \
  --content "How do I add authentication to the API?" \
  --tags "auth,question"

# Add an assistant response
cargo run -p claudemem-cli -- put my-project.cmem \
  --type assistant_message \
  --content "Implement JWT middleware using the tower-http crate" \
  --tags "auth,implementation"
```

## Step 4: Search Your Memories

Now let's search through what we've stored.

```bash
cargo run -p claudemem-cli -- search my-project.cmem "authentication"
```

**Output:**
```
Found 2 results (0.05s)

[0.95] obs-abc456
  Type: assistant_message
  Content: Implement JWT middleware using the tower-http crate
  Tags: auth, implementation
  Timestamp: 2026-02-06T10:00:04Z

[0.87] obs-def123
  Type: user_message
  Content: How do I add authentication to the API?
  Tags: auth, question
  Timestamp: 2026-02-06T10:00:03Z
```

**What just happened?**
- Hybrid search combined:
  - Full-text search (Tantivy BM25)
  - Vector similarity (HNSW)
  - Reciprocal Rank Fusion (RRF)
- Results ranked by relevance
- Sub-50ms latency

## Step 5: List All Observations

```bash
cargo run -p claudemem-cli -- list my-project.cmem
```

**Output:**
```
4 observations in my-project.cmem

obs-xyz789  [tool_use]         Read src/main.rs to understand entry point
obs-abc456  [decision]         Chose Axum over Actix-web...
obs-def123  [user_message]     How do I add authentication...
obs-ghi789  [assistant_message] Implement JWT middleware...
```

## Step 6: Generate a Summary

Let AI compress your observations into a concise summary.

```bash
cargo run -p claudemem-cli -- summarize my-project.cmem
```

**Output:**
```
✓ Generated summary: sum-jkl012

## Key Points

- Project uses Rust with Axum web framework
- Chose Axum for async performance over Actix-web
- Implementing JWT authentication using tower-http
- Main entry point is src/main.rs

Source: 4 observations
Compressed: 234 words → 67 words (71% reduction)
```

## Step 7: Query by Tag

Filter observations by tags.

```bash
cargo run -p claudemem-cli -- list my-project.cmem --tags auth
```

**Output:**
```
2 observations with tag 'auth'

obs-def123  [user_message]     How do I add authentication to the API?
obs-ghi789  [assistant_message] Implement JWT middleware using tower-http crate
```

## Step 8: Export for Claude Code

Export memories in a format suitable for Claude Code context injection.

```bash
cargo run -p claudemem-cli -- export my-project.cmem \
  --format claude-code \
  --output context.txt
```

**Output (context.txt):**
```markdown
# Project Memory Summary

## Recent Observations

- **Decision**: Chose Axum over Actix-web for better async performance
- **Implementation**: Implementing JWT authentication using tower-http
- **Question**: How do I add authentication to the API?

## Key Context

This project uses Rust with Axum framework. Currently working on authentication
implementation using JWT middleware from tower-http.

## Related Tags

#rust #architecture #auth #implementation
```

## Common Workflows

### Workflow 1: Code Review Session

```bash
# Create session store
cargo run -p claudemem-cli -- create code-review-2026-02-06.cmem

# Store observations during review
cargo run -p claudemem-cli -- put code-review-2026-02-06.cmem \
  --type tool_use \
  --content "Found potential null pointer dereference in src/parser.rs:45" \
  --tags "bug,security,high-priority"

# Generate summary after review
cargo run -p claudemem-cli -- summarize code-review-2026-02-06.cmem

# Export for team
cargo run -p claudemem-cli -- export code-review-2026-02-06.cmem \
  --format markdown \
  --output review-summary.md
```

### Workflow 2: Learning Session

```bash
# Create learning journal
cargo run -p claudemem-cli -- create learning-journal.cmem

# Store what you learned
cargo run -p claudemem-cli -- put learning-journal.cmem \
  --type pattern \
  --content "Rust's Result type is used for error handling, not exceptions" \
  --tags "rust,best-practices"

# Review later
cargo run -p claudemem-cli -- search learning-journal.cmem "error handling"
```

### Workflow 3: Debugging Session

```bash
# Track debugging progress
cargo run -p claudemem-cli -- create debug-session.cmem

# Store hypotheses
cargo run -p claudemem-cli -- put debug-session.cmem \
  --type fix \
  --content "Race condition in session manager: fixed by adding mutex" \
  --tags "bug,concurrency,fixed"

# Search for similar issues
cargo run -p claudemem-cli -- search debug-session.cmem "race condition"
```

## Integration with Claude Code

### Method 1: Hook Script Integration

Create a hook script in your Claude Code project:

```bash
# .claude/hooks/pre-task.sh
#!/bin/bash
cargo run -p claudemem-cli -- export .claude/project.cmem \
  --format claude-code \
  --output .claude/context.md
```

### Method 2: MCP Server

Start the MCP server:

```bash
cargo run -p claudemem-api -- --mcp --port 37777
```

Configure in Claude Code:

```json
{
  "mcpServers": {
    "claudemem": {
      "command": "cargo",
      "args": ["run", "-p", "claudemem-api", "--", "--mcp"]
    }
  }
}
```

## What's Next?

- [Configuration Reference](configuration.md) - Customize behavior
- [CLI Usage Guide](cli.md) - All CLI commands
- [API Documentation](../developer/api.md) - Programmatic usage
- [Migration Guide](../migration/migration-guide.md) - Migrate from TypeScript

## Tips for Success

1. **Be Specific**: Detailed observations yield better search results
2. **Use Tags**: Tag observations for easy filtering
3. **Summarize Regularly**: AI summaries compress your knowledge
4. **Export Often**: Keep your team in sync with exports
5. **Search Broadly**: Start with general terms, narrow down

## Troubleshooting

**Problem**: Command not found

**Solution:** Use `cargo run -p claudemem-cli --` or add to PATH:
```bash
export PATH="$PATH:$(pwd)/target/release"
```

**Problem**: Search returns no results

**Solution:** Check your query terms and try synonyms:
```bash
cargo run -p claudemem-cli -- search my-project.cmem "auth"  # Try broader terms
cargo run -p claudemem-cli -- search my-project.cmem "authentication"  # Try specific terms
```

**Problem**: Store file is large

**Solution:** Run summary to compress observations:
```bash
cargo run -p claudemem-cli -- summarize my-project.cmem
```

Happy memory building! 🧠
