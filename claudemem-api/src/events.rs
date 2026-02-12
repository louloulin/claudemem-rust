//! Event broadcasting system for Server-Sent Events (SSE)
//!
//! Provides real-time event streaming to connected clients.

use serde::Serialize;
use tokio::sync::broadcast;
use tracing::debug;

/// Event types that can be broadcasted
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// New observation created
    ObservationCreated {
        id: String,
        session_id: String,
        observation_type: String,
        timestamp: String,
    },

    /// Session started
    SessionStarted {
        id: String,
        project: String,
    },

    /// Session ended
    SessionEnded {
        id: String,
    },

    /// Summary created
    SummaryCreated {
        id: String,
        session_id: String,
    },

    /// System status update
    SystemStatus {
        daemon_running: bool,
        total_observations: usize,
        total_sessions: usize,
    },
}

/// Event broadcaster for SSE
#[derive(Clone)]
pub struct EventBroadcaster {
    sender: broadcast::Sender<Event>,
}

impl EventBroadcaster {
    /// Create a new event broadcaster
    pub fn new() -> Self {
        let (sender, _) = broadcast::channel(256);
        Self { sender }
    }

    /// Broadcast an event to all connected clients
    pub fn broadcast(&self, event: Event) {
        debug!("Broadcasting event: {:?}", event);
        // Ignore send errors (happens when no receivers)
        let _ = self.sender.send(event);
    }

    /// Subscribe to events
    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.sender.subscribe()
    }
}

impl Default for EventBroadcaster {
    fn default() -> Self {
        Self::new()
    }
}

/// Format an event as SSE data
pub fn format_sse_event(event: &Event) -> String {
    let json = serde_json::to_string(event).unwrap_or_else(|_| "{}".to_string());
    format!("data: {}\n\n", json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_serialization() {
        let event = Event::ObservationCreated {
            id: "obs-123".to_string(),
            session_id: "sess-456".to_string(),
            observation_type: "user_message".to_string(),
            timestamp: "2026-02-06T12:00:00Z".to_string(),
        };

        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("observation_created"));
        assert!(json.contains("obs-123"));
    }

    #[test]
    fn test_broadcaster_creation() {
        let broadcaster = EventBroadcaster::new();
        let _receiver = broadcaster.subscribe();
    }

    #[tokio::test]
    async fn test_broadcaster_broadcast() {
        let broadcaster = EventBroadcaster::new();
        let mut receiver = broadcaster.subscribe();

        let event = Event::SessionStarted {
            id: "sess-789".to_string(),
            project: "test".to_string(),
        };

        broadcaster.broadcast(event.clone());

        let received = receiver.recv().await.unwrap();
        match received {
            Event::SessionStarted { id, project } => {
                assert_eq!(id, "sess-789");
                assert_eq!(project, "test");
            }
            _ => panic!("Wrong event type"),
        }
    }

    #[test]
    fn test_sse_formatting() {
        let event = Event::ObservationCreated {
            id: "obs-1".to_string(),
            session_id: "sess-1".to_string(),
            observation_type: "user_message".to_string(),
            timestamp: "2026-02-06T12:00:00Z".to_string(),
        };

        let sse = format_sse_event(&event);
        assert!(sse.starts_with("data: "));
        assert!(sse.ends_with("\n\n"));
    }

    #[test]
    fn test_multiple_event_types() {
        let events = vec![
            Event::ObservationCreated {
                id: "obs-1".to_string(),
                session_id: "sess-1".to_string(),
                observation_type: "user_message".to_string(),
                timestamp: "2026-02-06T12:00:00Z".to_string(),
            },
            Event::SessionStarted {
                id: "sess-1".to_string(),
                project: "test".to_string(),
            },
            Event::SessionEnded {
                id: "sess-1".to_string(),
            },
            Event::SummaryCreated {
                id: "sum-1".to_string(),
                session_id: "sess-1".to_string(),
            },
            Event::SystemStatus {
                daemon_running: true,
                total_observations: 100,
                total_sessions: 10,
            },
        ];

        for event in events {
            let json = serde_json::to_string(&event).unwrap();
            assert!(!json.is_empty());
        }
    }
}
