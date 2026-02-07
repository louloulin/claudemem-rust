mod error;
mod prompts;
mod resources;
mod server;
mod types;

#[cfg(test)]
mod tests;

use crate::server::McpServer;
use crate::server::McpServerConfig;
use clap::Parser;
use tracing_subscriber;

/// Claude Memory MCP Server - Model Context Protocol server for Claude Code integration
#[derive(Parser, Debug)]
#[command(name = "claudemem-mcp")]
#[command(about = "Claude Memory MCP Server", long_about = None)]
struct Args {
    /// Daemon URL
    #[arg(long, default_value = "http://localhost:37777")]
    daemon_url: String,

    /// Server name
    #[arg(long, default_value = "claudemem-mcp")]
    server_name: String,

    /// Enable debug logging
    #[arg(long)]
    debug: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Initialize tracing
    let env_filter = if args.debug {
        tracing::level_filters::LevelFilter::DEBUG
    } else {
        tracing::level_filters::LevelFilter::INFO
    };

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::builder()
                .with_default_directive(env_filter.into())
                .from_env_lossy(),
        )
        .with_writer(std::io::stderr)
        .init();

    let config = McpServerConfig {
        server_name: args.server_name,
        server_version: env!("CARGO_PKG_VERSION").to_string(),
        daemon_url: args.daemon_url,
    };

    let server = McpServer::new(config);
    server.run()?;

    Ok(())
}
