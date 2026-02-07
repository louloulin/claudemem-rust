//! ClaudeMem HTTP API Server
//!
//! Runs the HTTP API server on port 37777

use claudemem_api::AppState;
use tokio::net::TcpListener;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

const DEFAULT_PORT: u16 = 37777;
const DEFAULT_HOST: &str = "127.0.0.1";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "claudemem_api=debug,tower_http=debug,axum=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Get configuration from environment
    let host = std::env::var("CLAUDEMEM_HOST").unwrap_or_else(|_| DEFAULT_HOST.to_string());
    let port = std::env::var("CLAUDEMEM_PORT")
        .unwrap_or_else(|_| DEFAULT_PORT.to_string())
        .parse::<u16>()?;
    let store_path = std::env::var("CLAUDEMEM_STORE")
        .unwrap_or_else(|_| "./claudemem.cmem".to_string());

    info!("Starting ClaudeMem API server");
    info!("Host: {}", host);
    info!("Port: {}", port);
    info!("Store: {}", store_path);

    // Create application state
    let state = AppState::with_store_path(store_path).await?;

    // Create router
    let app = claudemem_api::create_router(state);

    // Bind to address
    let addr = format!("{}:{}", host, port);
    let listener = TcpListener::bind(&addr).await?;
    info!("Server listening on http://{}", addr);

    // Start server
    axum::serve(listener, app).await?;

    Ok(())
}
