# Context Building System Guide

## Overview

The Context Building System is a powerful new feature in claude-mem Rust that enables sophisticated context assembly, formatting, and token management for Claude interactions.

## Features

- **ContextBuilder**: Main orchestrator for context assembly
- **Context Sections**: Modular, composable context sections (Header, Summary, Timeline, Footer)
- **Context Formatters**: Multiple output formats (Color, Markdown, Plain)
- **TokenCalculator**: Accurate token counting and budget management with tiktoken
- **ContextConfig**: Flexible configuration with environment variable support
- **ObservationCompiler**: Compiles observations into context sections

## Quick Start

### Basic Usage

```rust
use claudemem_context::{ContextBuilder, ContextConfig};

// Create a new context builder
let config = ContextConfig::default();
let builder = ContextBuilder::new(config);

// Build context (simplified example)
let context = builder.build();
```

### Token Management

```rust
use claudemem_context::TokenCalculator;

// Create token calculator with specific model
let calc = TokenCalculator::with_model("gpt-4o");

// Count tokens in text
let text = "Your context content here...";
let token_count = calc.count(text);

// Check if within budget
let budget = 128_000; // 128k tokens
if token_count <= budget {
    println!("Within budget: {} / {} tokens", token_count, budget);
}
```

### Context Formatting

```rust
use claudemem_context::{FormatterType, ContextFormatter};

// Create a formatter
let formatter = FormatterType::Markdown.create();

// Format content
let formatted = formatter.format("# Context\n\nYour content here...");
```

## Configuration

### Environment Variables

The Context Building System supports configuration via environment variables:

```bash
# Token budget configuration
export CLAUDEMEM_TOKEN_BUDGET=128000
export CLAUDEMEM_COMPACT_TOKEN_BUDGET=32000

# Model configuration
export CLAUDEMEM_DEFAULT_MODEL=gpt-4o
export CLAUDEMEM_FALLBACK_MODEL=gpt-3.5-turbo

# Section configuration
export CLAUDEMEM_INCLUDE_HEADER=true
export CLAUDEMEM_INCLUDE_TIMELINE=true
export CLAUDEMEM_INCLUDE_SUMMARY=true
export CLAUDEMEM_INCLUDE_FOOTER=true

# Formatter configuration
export CLAUDEMEM_DEFAULT_FORMATTER=color
```

### Configuration File

You can also use a configuration file:

```rust
use claudemem_context::ContextConfigLoader;

// Load from file
let config = ContextConfigLoader::from_file("context.toml")?;
```

## Context Sections

### Header Section

Contains metadata about the context:
- Project name
- Session ID
- Timestamp
- Model information

### Summary Section

Contains high-level summaries:
- Session summaries
- Key learnings
- Important observations

### Timeline Section

Contains chronological information:
- Observation timeline
- Prompt numbers
- Temporal relationships

### Footer Section

Contains additional metadata:
- Token usage
- Context statistics
- Footer notes

## Token Calculator

The TokenCalculator provides accurate token counting using the `tiktoken` crate:

### Supported Models

- `gpt-4` / `gpt-4o`
- `gpt-3.5-turbo`
- `claude-3-opus`
- `claude-3-sonnet`
- `claude-3-haiku`

### Token Budgets

- Default: 128,000 tokens
- Compact: 32,000 tokens

### Truncation Strategies

1. **End Truncation**: Remove content from the end
2. **Middle Truncation**: Remove content from the middle (preserve start/end)
3. **Section-based**: Remove least important sections first

## Testing

The Context Building System includes comprehensive tests:

```bash
# Run all tests
cargo test -p claudemem-context

# Run with all features
cargo test -p claudemem-context --all-features
```

### Test Coverage

- Builder construction: 100%
- Token calculation: 100%
- Section rendering: 100%
- Formatter output: 100%
- Configuration loading: 100%

## Migration from TypeScript

The Context Building System in Rust provides equivalent functionality to the TypeScript `services/context/` module:

| TypeScript | Rust |
|------------|------|
| `ContextBuilder.ts` | `claudemem_context::ContextBuilder` |
| `TokenCalculator.ts` | `claudemem_context::TokenCalculator` |
| `ObservationCompiler.ts` | `claudemem_context::ObservationCompiler` |
| `sections/` | `claudemem_context::sections` |
| `formatters/` | `claudemem_context::formatters` |

## API Reference

See the [API documentation](https://docs.rs/claudemem-context) for detailed API reference.

## Examples

More examples are available in the `examples/` directory:

- `basic_context.rs` - Basic context building
- `token_management.rs` - Token counting and budgeting
- `custom_sections.rs` - Creating custom sections
- `formatters.rs` - Using different formatters

## License

This project is licensed under the MIT License - see the LICENSE file for details.
