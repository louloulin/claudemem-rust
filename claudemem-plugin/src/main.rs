//! ClaudeMem Plugin CLI for Claude Code integration

mod daemon;
mod error;
mod observation;
mod setup;
mod start;
mod summarize;
mod user_prompt_submit;

use clap::{Parser, Subcommand};
use error::{PluginError, PluginResult};
use std::io::{self, Read};

#[derive(Parser)]
#[command(name = "claudemem-plugin")]
#[command(about = "ClaudeMem Plugin - Claude Code integration", long_about = None)]
#[command(version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize plugin configuration
    Setup,

    /// Start a new Claude Code session
    Start {
        /// Session ID from Claude Code
        #[arg(long)]
        session_id: String,

        /// Path to Claude Code session file
        #[arg(long)]
        session_file: String,

        /// Workspace directory
        #[arg(long)]
        workspace: String,
    },

    /// Handle user prompt submission (inject context)
    UserPromptSubmit {
        /// Session ID
        #[arg(long)]
        session_id: String,

        /// Project identifier (optional)
        #[arg(long)]
        project: Option<String>,

        /// User's prompt text (read from stdin if not provided)
        #[arg(long)]
        user_prompt: Option<String>,

        /// Additional context (JSON string, optional)
        #[arg(long)]
        context: Option<String>,

        /// Timestamp (ISO 8601, optional)
        #[arg(long)]
        timestamp: Option<String>,
    },

    /// Record an observation from tool use
    Observation {
        /// Session ID
        #[arg(long)]
        session_id: String,

        /// Tool name (e.g., "mcp__serena__read_file")
        #[arg(long)]
        tool: String,

        /// Tool input (JSON string)
        #[arg(long)]
        input: String,

        /// Tool output (JSON string)
        #[arg(long)]
        output: String,

        /// ISO 8601 timestamp (optional)
        #[arg(long)]
        timestamp: Option<String>,
    },

    /// Generate session summary
    Summarize {
        /// Session ID
        #[arg(long)]
        session_id: String,
    },
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let result: PluginResult<()> = match cli.command {
        Commands::Setup => {
            let response = setup::execute_setup().await;
            match response {
                Ok(r) => {
                    println!("{}", serde_json::to_string(&r).unwrap());
                    Ok(())
                }
                Err(e) => Err(e),
            }
        }
        Commands::Start {
            session_id,
            session_file,
            workspace,
        } => {
            let response = start::execute_start(session_id, session_file, workspace).await;
            match response {
                Ok(r) => {
                    println!("{}", serde_json::to_string(&r).unwrap());
                    Ok(())
                }
                Err(e) => Err(e),
            }
        }

        Commands::UserPromptSubmit {
            session_id,
            project,
            user_prompt,
            context,
            timestamp,
        } => {
            // Read user prompt from stdin if not provided as argument
            let user_prompt = match user_prompt {
                Some(p) => p,
                None => {
                    let mut buffer = String::new();
                    io::stdin().read_to_string(&mut buffer)?;
                    buffer.trim().to_string()
                }
            };

            let input = user_prompt_submit::UserPromptInput {
                session_id,
                project,
                user_prompt,
                context,
                timestamp,
            };

            let response = user_prompt_submit::execute_user_prompt_submit(input).await;
            match response {
                Ok(r) => {
                    println!("{}", serde_json::to_string(&r).unwrap());
                    Ok(())
                }
                Err(e) => Err(e),
            }
        }
        Commands::Observation {
            session_id,
            tool,
            input,
            output,
            timestamp,
        } => {
            let response =
                observation::execute_observation(session_id, tool, input, output, timestamp).await;
            match response {
                Ok(r) => {
                    println!("{}", serde_json::to_string(&r).unwrap());
                    Ok(())
                }
                Err(e) => Err(e),
            }
        }
        Commands::Summarize { session_id } => {
            let response = summarize::execute_summarize(session_id).await;
            match response {
                Ok(r) => {
                    println!("{}", serde_json::to_string(&r).unwrap());
                    Ok(())
                }
                Err(e) => Err(e),
            }
        }
    };

    // Handle errors
    if let Err(error) = result {
        handle_error(error);
    }
}

/// Handle error and output JSON to stderr
fn handle_error(error: PluginError) {
    let error_response = serde_json::json!({
        "status": "error",
        "message": error.to_string()
    });

    eprintln!("{}", error_response);

    // Exit with appropriate code (already called in main)
    let exit_code = error.exit_code();
    std::process::exit(exit_code);
}
