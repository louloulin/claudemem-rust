//! Application state

use std::sync::Arc;

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    /// Memory store path
    pub store_path: Arc<String>,
}

impl AppState {
    /// Create a new application state
    pub fn new() -> Self {
        Self {
            store_path: Arc::new("./claudemem.cmem".to_string()),
        }
    }

    /// Create a new application state with a specific store path
    pub fn with_store_path(path: String) -> Self {
        Self {
            store_path: Arc::new(path),
        }
    }

    /// Get the store path
    pub fn store_path(&self) -> &str {
        &self.store_path
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
