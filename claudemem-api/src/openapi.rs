//! OpenAPI Documentation
//!
//! Serves OpenAPI 3.0 specification for the API.

use axum::response::IntoResponse;
use axum::Json;

/// OpenAPI specification for ClaudeMem API
pub async fn openapi_spec() -> impl IntoResponse {
    Json(serde_json::json!({
        "openapi": "3.0.0",
        "info": {
            "title": "ClaudeMem API",
            "version": "0.1.0",
            "description": "High-performance memory storage and retrieval for Claude Code",
            "contact": {
                "name": "ClaudeMem Team"
            },
            "license": {
                "name": "MIT"
            }
        },
        "servers": [
            {
                "url": "http://localhost:37777",
                "description": "Local development server"
            }
        ],
        "paths": {
            "/health": {
                "get": {
                    "summary": "Health check",
                    "description": "Check if the API is running",
                    "tags": ["health"],
                    "responses": {
                        "200": {
                            "description": "API is healthy",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/HealthResponse"
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/metrics": {
                "get": {
                    "summary": "Get metrics",
                    "description": "Get API metrics and statistics",
                    "tags": ["health"],
                    "responses": {
                        "200": {
                            "description": "Metrics retrieved",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/MetricsResponse"
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/api/health": {
                "get": {
                    "summary": "API health check",
                    "description": "Check if the API endpoints are operational",
                    "tags": ["health"],
                    "responses": {
                        "200": {
                            "description": "API is healthy",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/HealthResponse"
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/api/observations": {
                "post": {
                    "summary": "Create observation",
                    "description": "Store a new observation",
                    "tags": ["observations"],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {
                                    "$ref": "#/components/schemas/ObservationData"
                                }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Observation created",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/CreateObservationResponse"
                                    }
                                }
                            }
                        }
                    }
                },
                "get": {
                    "summary": "List observations",
                    "description": "Get all observations with pagination",
                    "tags": ["observations"],
                    "parameters": [
                        {
                            "name": "offset",
                            "in": "query",
                            "schema": {"type": "integer"}
                        },
                        {
                            "name": "limit",
                            "in": "query",
                            "schema": {"type": "integer"}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Observations retrieved",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/ObservationsListResponse"
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/api/observations/{id}": {
                "get": {
                    "summary": "Get observation",
                    "description": "Get a specific observation by ID",
                    "tags": ["observations"],
                    "parameters": [
                        {
                            "name": "id",
                            "in": "path",
                            "required": true,
                            "schema": {"type": "string"}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Observation retrieved",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/ObservationResponse"
                                    }
                                }
                            }
                        }
                    }
                },
                "delete": {
                    "summary": "Delete observation",
                    "description": "Delete a specific observation",
                    "tags": ["observations"],
                    "parameters": [
                        {
                            "name": "id",
                            "in": "path",
                            "required": true,
                            "schema": {"type": "string"}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Observation deleted",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/DeleteObservationResponse"
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/api/search": {
                "post": {
                    "summary": "Search memories",
                    "description": "Hybrid text and vector search",
                    "tags": ["search"],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {
                                    "$ref": "#/components/schemas/SearchRequest"
                                }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Search results",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/SearchResponse"
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/api/timeline/{session_id}": {
                "get": {
                    "summary": "Get timeline",
                    "description": "Get observations timeline for a session",
                    "tags": ["search"],
                    "parameters": [
                        {
                            "name": "session_id",
                            "in": "path",
                            "required": true,
                            "schema": {"type": "string"}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Timeline retrieved",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "object",
                                        "properties": {
                                            "session_id": {"type": "string"},
                                            "entries": {
                                                "type": "array",
                                                "items": {
                                                    "$ref": "#/components/schemas/TimelineEntry"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/api/sessions": {
                "post": {
                    "summary": "Create session",
                    "description": "Create a new session",
                    "tags": ["sessions"],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {
                                    "$ref": "#/components/schemas/CreateSessionRequest"
                                }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Session created",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/CreateSessionResponse"
                                    }
                                }
                            }
                        }
                    }
                },
                "get": {
                    "summary": "List sessions",
                    "description": "Get all sessions with pagination",
                    "tags": ["sessions"],
                    "parameters": [
                        {
                            "name": "offset",
                            "in": "query",
                            "schema": {"type": "integer"}
                        },
                        {
                            "name": "limit",
                            "in": "query",
                            "schema": {"type": "integer"}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Sessions retrieved",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/SessionsListResponse"
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/api/sessions/{id}": {
                "get": {
                    "summary": "Get session",
                    "description": "Get a specific session by ID",
                    "tags": ["sessions"],
                    "parameters": [
                        {
                            "name": "id",
                            "in": "path",
                            "required": true,
                            "schema": {"type": "string"}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Session retrieved",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/SessionResponse"
                                    }
                                }
                            }
                        }
                    }
                },
                "put": {
                    "summary": "Update session",
                    "description": "Update session properties",
                    "tags": ["sessions"],
                    "parameters": [
                        {
                            "name": "id",
                            "in": "path",
                            "required": true,
                            "schema": {"type": "string"}
                        }
                    ],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {
                                    "$ref": "#/components/schemas/UpdateSessionRequest"
                                }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Session updated",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/UpdateSessionResponse"
                                    }
                                }
                            }
                        }
                    }
                },
                "delete": {
                    "summary": "End session",
                    "description": "End a session",
                    "tags": ["sessions"],
                    "parameters": [
                        {
                            "name": "id",
                            "in": "path",
                            "required": true,
                            "schema": {"type": "string"}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Session ended",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/EndSessionResponse"
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/api/summaries": {
                "post": {
                    "summary": "Create summary",
                    "description": "Generate a summary for a session",
                    "tags": ["summaries"],
                    "requestBody": {
                        "required": true,
                        "content": {
                            "application/json": {
                                "schema": {
                                    "$ref": "#/components/schemas/CreateSummaryRequest"
                                }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Summary created",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/CreateSummaryResponse"
                                    }
                                }
                            }
                        }
                    }
                }
            },
            "/api/summaries/{id}": {
                "get": {
                    "summary": "Get summary",
                    "description": "Get a specific summary by ID",
                    "tags": ["summaries"],
                    "parameters": [
                        {
                            "name": "id",
                            "in": "path",
                            "required": true,
                            "schema": {"type": "string"}
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "Summary retrieved",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/SummaryResponse"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
        "components": {
            "schemas": {
                "HealthResponse": {
                    "type": "object",
                    "properties": {
                        "status": {"type": "string"},
                        "version": {"type": "string"}
                    }
                },
                "MetricsResponse": {
                    "type": "object",
                    "properties": {
                        "uptime_seconds": {"type": "integer"},
                        "total_memories": {"type": "integer"},
                        "total_sessions": {"type": "integer"},
                        "total_observations": {"type": "integer"}
                    }
                },
                "ObservationData": {
                    "type": "object",
                    "required": ["session_id", "timestamp", "observation_type", "content"],
                    "properties": {
                        "session_id": {"type": "string"},
                        "timestamp": {"type": "string", "format": "date-time"},
                        "observation_type": {"type": "string", "enum": ["user_message", "assistant_message", "tool_use", "tool_result", "system", "other"]},
                        "content": {"type": "string"},
                        "metadata": {"type": "object"},
                        "embedding": {"type": "array", "items": {"type": "number"}}
                    }
                },
                "CreateObservationResponse": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string"}
                    }
                },
                "ObservationResponse": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string"},
                        "session_id": {"type": "string"},
                        "timestamp": {"type": "string", "format": "date-time"},
                        "observation_type": {"type": "string"},
                        "content": {"type": "string"},
                        "metadata": {"type": "object"}
                    }
                },
                "ObservationsListResponse": {
                    "type": "object",
                    "properties": {
                        "observations": {"type": "array", "items": {"$ref": "#/components/schemas/ObservationResponse"}},
                        "offset": {"type": "integer"},
                        "limit": {"type": "integer"},
                        "total": {"type": "integer"}
                    }
                },
                "DeleteObservationResponse": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string"},
                        "deleted": {"type": "boolean"}
                    }
                },
                "TimelineEntry": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string"},
                        "timestamp": {"type": "string", "format": "date-time"},
                        "content": {"type": "string"},
                        "observation_type": {"type": "string"}
                    }
                },
                "SearchRequest": {
                    "type": "object",
                    "properties": {
                        "query": {"type": "string"},
                        "embedding": {"type": "array", "items": {"type": "number"}},
                        "limit": {"type": "integer"}
                    }
                },
                "SearchResponse": {
                    "type": "object",
                    "properties": {
                        "results": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "properties": {
                                    "id": {"type": "string"},
                                    "score": {"type": "number"},
                                    "content": {"type": "string"}
                                }
                            }
                        },
                        "query": {"type": "string"}
                    }
                },
                "CreateSessionRequest": {
                    "type": "object",
                    "required": ["project", "user_prompt"],
                    "properties": {
                        "project": {"type": "string"},
                        "user_prompt": {"type": "string"}
                    }
                },
                "CreateSessionResponse": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string"}
                    }
                },
                "SessionResponse": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string"},
                        "project": {"type": "string"},
                        "user_prompt": {"type": "string"},
                        "status": {"type": "string"},
                        "started_at": {"type": "string", "format": "date-time"},
                        "observation_count": {"type": "integer"}
                    }
                },
                "SessionsListResponse": {
                    "type": "object",
                    "properties": {
                        "sessions": {"type": "array", "items": {"$ref": "#/components/schemas/SessionResponse"}},
                        "total": {"type": "integer"}
                    }
                },
                "UpdateSessionRequest": {
                    "type": "object",
                    "properties": {
                        "project": {"type": "string"},
                        "user_prompt": {"type": "string"},
                        "status": {"type": "string"}
                    }
                },
                "UpdateSessionResponse": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string"},
                        "updated": {"type": "boolean"}
                    }
                },
                "EndSessionResponse": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string"},
                        "ended": {"type": "boolean"}
                    }
                },
                "CreateSummaryRequest": {
                    "type": "object",
                    "required": ["session_id"],
                    "properties": {
                        "session_id": {"type": "string"},
                        "levels": {"type": "array", "items": {"type": "string"}}
                    }
                },
                "CreateSummaryResponse": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string"},
                        "session_id": {"type": "string"},
                        "summary": {"type": "string"}
                    }
                },
                "SummaryResponse": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string"},
                        "session_id": {"type": "string"},
                        "content": {"type": "string"},
                        "created_at": {"type": "string", "format": "date-time"}
                    }
                }
            }
        },
        "tags": [
            {
                "name": "health",
                "description": "Health check and monitoring endpoints"
            },
            {
                "name": "observations",
                "description": "Observation CRUD operations"
            },
            {
                "name": "search",
                "description": "Search and retrieval operations"
            },
            {
                "name": "sessions",
                "description": "Session management operations"
            },
            {
                "name": "summaries",
                "description": "Summary management operations"
            }
        ]
    }))
}
