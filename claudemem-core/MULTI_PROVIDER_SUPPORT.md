# Multi-Provider AI Support

## Overview

ClaudeMem Rust now supports multiple AI providers through a unified interface:

- **Claude** (Anthropic) - Primary provider
- **Gemini** (Google) - Alternative provider
- **OpenRouter** - Unified access to multiple models

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                     ProviderManager                          │
│          (Manages multiple AI providers)                     │
└─────────────────────────────────────────────────────────────┘
                           │
                           │ Switches between providers
                           ▼
┌─────────────────────────────────────────────────────────────┐
│                    AIProvider Trait                          │
│  - chat(request: ChatRequest) -> ChatResponse               │
│  - is_available() -> bool                                    │
│  - supported_models() -> Vec<String>                         │
│  - estimate_cost(request) -> Option<f64>                     │
└─────────────────────────────────────────────────────────────┘
           │              │              │
           ▼              ▼              ▼
    ┌──────────┐   ┌──────────┐   ┌──────────┐
    │  Claude  │   │  Gemini  │   │OpenRouter│
    │ Provider │   │ Provider │   │ Provider │
    └──────────┘   └──────────┘   └──────────┘
```

## Usage

### Basic Usage

```rust
use claudemem_core::{ProviderManager, ProviderType, ChatRequest};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create manager
    let manager = ProviderManager::from_env().await?;

    // Use default provider
    let request = ChatRequest::new()
        .system("You are a helpful assistant")
        .user("What is the capital of France?");

    let response = manager.chat(request).await?;
    println!("Response: {}", response.content);

    // Use specific provider
    let gemini_response = manager.chat_with(ProviderType::Gemini, request).await?;
    println!("Gemini response: {}", gemini_response.content);

    Ok(())
}
```

### Provider Registration

```rust
use claudemem_core::{ProviderManager, ProviderConfig, ProviderType};

async fn setup_providers() -> Result<ProviderManager, ProviderError> {
    let manager = ProviderManager::new();

    // Register Claude
    let claude_config = ProviderConfig {
        api_key: std::env::var("ANTHROPIC_API_KEY")?,
        base_url: None,
        default_model: "claude-3-opus-20240229".to_string(),
        timeout_seconds: 60,
        max_retries: 3,
        settings: HashMap::new(),
    };
    manager.register_claude(claude_config).await?;

    // Register Gemini
    let gemini_config = ProviderConfig {
        api_key: std::env::var("GEMINI_API_KEY")?,
        base_url: None,
        default_model: "gemini-pro".to_string(),
        timeout_seconds: 60,
        max_retries: 3,
        settings: HashMap::new(),
    };
    manager.register_gemini(gemini_config).await?;

    // Register OpenRouter
    let openrouter_config = ProviderConfig {
        api_key: std::env::var("OPENROUTER_API_KEY")?,
        base_url: None,
        default_model: "anthropic/claude-3-opus".to_string(),
        timeout_seconds: 60,
        max_retries: 3,
        settings: HashMap::new(),
    };
    manager.register_openrouter(openrouter_config).await?;

    // Set default
    manager.set_default(ProviderType::Claude).await?;

    Ok(manager)
}
```

### Chat Request Builder

```rust
use claudemem_core::ChatRequest;

let request = ChatRequest::new()
    .system("You are a helpful assistant")
    .user("Hello!")
    .assistant("Hi! How can I help you?")
    .user("What's the weather?")
    .with_model("claude-3-opus-20240229")
    .with_temperature(0.7)
    .with_max_tokens(4096);
```

### Provider Selection

```rust
// Automatic selection (priority: Claude > OpenRouter > Gemini)
let best = manager.select_best_provider().await;

// Manual selection
manager.set_default(ProviderType::Gemini).await?;

// Check availability
if manager.is_available(&ProviderType::Claude).await {
    println!("Claude is available");
}

// List all registered providers
let providers = manager.list_providers().await;
for provider in providers {
    if let Some(info) = manager.get_provider_info(&provider).await {
        println!("{}: {} (available: {})",
            info.name, info.default_model, info.available);
    }
}
```

### Cost Estimation

```rust
let request = ChatRequest::new()
    .user("Write a 1000-word essay");

if let Some(cost) = provider.estimate_cost(&request) {
    println!("Estimated cost: ${:.4f}", cost);
}
```

## Provider Details

### Claude Provider

- **API**: Anthropic Messages API
- **Default Model**: claude-3-opus-20240229
- **Supported Models**: claude-3-opus, claude-3-sonnet, claude-3-haiku
- **Environment Variable**: `ANTHROPIC_API_KEY`
- **Cost (per 1K tokens)**: Input $0.015, Output $0.075

```rust
use claudemem_core::ClaudeProvider;

let provider = ClaudeProvider::from_env()?;
let response = provider.chat(request).await?;
```

### Gemini Provider

- **API**: Google Generative AI API
- **Default Model**: gemini-pro
- **Supported Models**: gemini-pro, gemini-pro-vision
- **Environment Variable**: `GEMINI_API_KEY` or `GOOGLE_API_KEY`
- **Cost**: Pay-per-use via Google Cloud

```rust
use claudemem_core::GeminiProvider;

let provider = GeminiProvider::from_env()?;
let response = provider.chat(request).await?;
```

### OpenRouter Provider

- **API**: OpenAI-compatible API
- **Default Model**: anthropic/claude-3-opus
- **Supported Models**: 100+ models via OpenRouter
- **Environment Variable**: `OPENROUTER_API_KEY`
- **Cost**: Varies by model

```rust
use claudemem_core::OpenRouterProvider;

let provider = OpenRouterProvider::from_env()?;
let response = provider.chat(request).await?;
```

## Error Handling

```rust
use claudemem_core::ProviderError;

match manager.chat(request).await {
    Ok(response) => println!("Success: {}", response.content),
    Err(ProviderError::AuthFailed(msg)) => eprintln!("Auth failed: {}", msg),
    Err(ProviderError::RateLimited(msg)) => {
        eprintln!("Rate limited: {}", msg);
        // Try fallback provider
        let fallback = manager.chat_with(ProviderType::Gemini, request).await?;
    }
    Err(ProviderError::Timeout) => eprintln!("Request timed out"),
    Err(ProviderError::ModelNotFound(model)) => eprintln!("Model not found: {}", model),
    Err(e) => eprintln!("Error: {}", e),
}
```

## Priority-Based Selection

The manager automatically selects the best available provider:

1. **Claude** (highest priority)
   - Best for complex reasoning
   - Highest cost
   - Best quality

2. **OpenRouter** (medium priority)
   - Access to many models
   - Flexible pricing
   - Good availability

3. **Gemini** (lowest priority)
   - Google's model
   - Competitive pricing
   - Good performance

```rust
// Automatic best provider selection
if let Some(best) = manager.select_best_provider().await {
    manager.set_default(best).await?;
}
```

## Configuration

### Environment Variables

```bash
# Claude (Anthropic)
export ANTHROPIC_API_KEY="sk-ant-..."

# Gemini (Google)
export GEMINI_API_KEY="AIza..."
# or
export GOOGLE_API_KEY="AIza..."

# OpenRouter
export OPENROUTER_API_KEY="sk-or-..."
```

### Configuration File

```rust
use std::collections::HashMap;

let config = ProviderConfig {
    api_key: "your-api-key".to_string(),
    base_url: Some("https://custom-endpoint.com".to_string()),
    default_model: "claude-3-opus".to_string(),
    timeout_seconds: 120,
    max_retries: 5,
    settings: {
        let mut s = HashMap::new();
        s.insert("max_tokens".to_string(), "8192".to_string());
        s
    },
};
```

## Response Structure

```rust
pub struct ChatResponse {
    /// Response content
    pub content: String,

    /// Model used
    pub model: String,

    /// Provider name
    pub provider: String,

    /// Token usage
    pub usage: TokenUsage,

    /// Finish reason
    pub finish_reason: FinishReason,

    /// Additional metadata
    pub metadata: HashMap<String, String>,
}

pub struct TokenUsage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub total_tokens: u64,
}

pub enum FinishReason {
    Stop,
    Length,
    ContentFilter,
    Error,
    Other,
}
```

## Testing

```bash
# Run all provider tests
cargo test --package claudemem-core --lib providers

# Run specific provider tests
cargo test --package claudemem-core --lib providers::claude
cargo test --package claudemem-core --lib providers::gemini
cargo test --package claudemem-core --lib providers::openrouter
cargo test --package claudemem-core --lib providers::manager
```

## Migration from Single Provider

### Before (TypeScript)

```typescript
// Only Claude available
const response = await anthropic.messages.create({
    model: "claude-3-opus",
    messages: [{ role: "user", content: "Hello" }],
});
```

### After (Rust)

```rust
// Multiple providers available
let manager = ProviderManager::from_env().await?;
let response = manager.chat(ChatRequest::new().user("Hello")).await?;

// Or use specific provider
let claude_response = manager.chat_with(
    ProviderType::Claude,
    ChatRequest::new().user("Hello")
).await?;
```

## Benefits

1. ✅ **Flexibility**: Switch between providers based on needs
2. ✅ **Reliability**: Fallback to alternative providers
3. ✅ **Cost Optimization**: Choose cost-effective providers
4. ✅ **Model Variety**: Access to 100+ models via OpenRouter
5. ✅ **Unified Interface**: Single API for all providers
6. ✅ **Priority-Based Selection**: Automatic best provider selection
7. ✅ **Cost Estimation**: Know costs before making requests

## Future Enhancements

1. **Streaming Support**: Real-time response streaming
2. **Load Balancing**: Distribute requests across providers
3. **Cost Tracking**: Track and report usage costs
4. **Caching**: Response caching for repeated queries
5. **Rate Limit Handling**: Automatic retry with backoff
6. **Custom Providers**: Support for custom/local providers

## API Reference

### ProviderManager

- `new()` - Create new manager
- `from_env()` - Create and configure from environment
- `register_provider(type, provider)` - Register a provider
- `register_claude(config)` - Register Claude provider
- `register_gemini(config)` - Register Gemini provider
- `register_openrouter(config)` - Register OpenRouter provider
- `set_default(type)` - Set default provider
- `get_default()` - Get default provider type
- `chat(request)` - Send chat request using default provider
- `chat_with(type, request)` - Send chat request using specific provider
- `is_available(type)` - Check if provider is available
- `list_providers()` - List all registered providers
- `get_provider_info(type)` - Get provider information
- `select_best_provider()` - Select best available provider

### AIProvider Trait

- `name()` - Get provider name
- `chat(request)` - Send chat request
- `is_available()` - Check availability
- `supported_models()` - Get supported models
- `default_model()` - Get default model
- `estimate_cost(request)` - Estimate request cost

### ChatRequest Builder

- `new()` - Create new request
- `system(content)` - Add system message
- `user(content)` - Add user message
- `assistant(content)` - Add assistant message
- `with_model(model)` - Set model
- `with_temperature(temp)` - Set temperature
- `with_max_tokens(max)` - Set max tokens
