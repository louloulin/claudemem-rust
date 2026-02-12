//! Application state

use crate::events::EventBroadcaster;
use claudemem_store::{MemStore, ObservationsStore, SessionsStore};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    /// Memory store
    pub store: Arc<RwLock<MemStore>>,
    /// Observations store
    pub observations: Arc<RwLock<ObservationsStore>>,
    /// Sessions store
    pub sessions: Arc<RwLock<SessionsStore>>,
    /// Event broadcaster for SSE
    pub events: EventBroadcaster,
}

impl AppState {
    /// Create a new application state
    pub async fn new() -> Result<Self, anyhow::Error> {
        let store = MemStore::create("./claudemem.cmem")?;
        let observations = ObservationsStore::new();
        let sessions = SessionsStore::new();
        let events = EventBroadcaster::new();

        Ok(Self {
            store: Arc::new(RwLock::new(store)),
            observations: Arc::new(RwLock::new(observations)),
            sessions: Arc::new(RwLock::new(sessions)),
            events,
        })
    }

    /// Create a new application state with a specific store path
    pub async fn with_store_path(path: String) -> Result<Self, anyhow::Error> {
        let store = MemStore::create(&path)?;
        let observations = ObservationsStore::new();
        let sessions = SessionsStore::new();
        let events = EventBroadcaster::new();

        Ok(Self {
            store: Arc::new(RwLock::new(store)),
            observations: Arc::new(RwLock::new(observations)),
            sessions: Arc::new(RwLock::new(sessions)),
            events,
        })
    }

    /// Open an existing store
    pub async fn open(path: String) -> Result<Self, anyhow::Error> {
        let store = MemStore::open(&path)?;
        let observations = ObservationsStore::new();
        let sessions = SessionsStore::new();
        let events = EventBroadcaster::new();

        // TODO: Load observations and sessions from MemStore

        Ok(Self {
            store: Arc::new(RwLock::new(store)),
            observations: Arc::new(RwLock::new(observations)),
            sessions: Arc::new(RwLock::new(sessions)),
            events,
        })
    }
}

impl Default for AppState {
    fn default() -> Self {
        // This is a synchronous default for testing
        // In production, use new() or with_store_path()
        Self {
            store: Arc::new(RwLock::new(
                MemStore::create("./claudemem.cmem").expect("Failed to create default store"),
            )),
            observations: Arc::new(RwLock::new(ObservationsStore::new())),
            sessions: Arc::new(RwLock::new(SessionsStore::new())),
            events: EventBroadcaster::new(),
        }
    }
}
