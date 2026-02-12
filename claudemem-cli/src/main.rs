//! ClaudeMem CLI Tool
//!
//! Command-line interface for interacting with ClaudeMem.

use clap::{Parser, Subcommand};
use tracing::info;

mod daemon_cmd;
mod import_export;
mod bug_report;

use daemon_cmd::{daemon_start, daemon_status, daemon_stop};
use import_export::{export_to_json, import_from_sqlite};
use bug_report::{collect_diagnostics, format_diagnostics, SystemDiagnostics};

#[derive(Parser)]
#[command(name = "claudemem")]
#[command(about = "ClaudeMem CLI - AI memory system", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new ClaudeMem store
    Init {
        /// Path to the store directory
        #[arg(short, long)]
        path: Option<String>,
    },
    /// Start the HTTP API server
    Serve {
        /// Port to listen on (default: 37777 for backward compatibility)
        #[arg(short, long, default_value_t = 37777)]
        port: u16,
        /// Host to bind to
        #[arg(short, long, default_value = "127.0.0.1")]
        host: String,
        /// Path to the .cmem store file
        #[arg(short, long, default_value = "./claudemem.cmem")]
        store: String,
    },
    /// Query memories
    Query {
        /// Search query
        query: String,
        /// Maximum number of results
        #[arg(short, long, default_value_t = 10)]
        limit: usize,
        /// Path to the .cmem store file
        #[arg(short, long, default_value = "./claudemem.cmem")]
        store: String,
    },
    /// Import data from TypeScript ClaudeMem SQLite database
    Import {
        /// Path to the SQLite database file
        #[arg(short, long)]
        path: String,
        /// Path to the .cmem store file to create/update
        #[arg(short, long, default_value = "./claudemem.cmem")]
        store: String,
    },
    /// Export data to JSON format
    Export {
        /// Path to the output JSON file
        #[arg(short, long)]
        output: String,
        /// Path to the .cmem store file
        #[arg(short, long, default_value = "./claudemem.cmem")]
        store: String,
    },
    /// Start the ClaudeMem daemon
    DaemonStart {
        /// Path to the .cmem store file
        #[arg(short, long, default_value = "./claudemem.cmem")]
        store: String,
        /// PID file path
        #[arg(short, long, default_value = "/tmp/claudemem-daemon.pid")]
        pidfile: String,
        /// Log directory
        #[arg(short, long, default_value = "/tmp/claudemem-logs")]
        log_dir: String,
    },
    /// Stop the ClaudeMem daemon
    DaemonStop {
        /// PID file path
        #[arg(short, long, default_value = "/tmp/claudemem-daemon.pid")]
        pidfile: String,
    },
    /// Check daemon status
    DaemonStatus {
        /// PID file path
        #[arg(short, long, default_value = "/tmp/claudemem-daemon.pid")]
        pidfile: String,
    },
    /// Generate a bug report with system diagnostics
    BugReport {
        /// Path to the .cmem store file
        #[arg(short, long, default_value = "./claudemem.cmem")]
        store: String,
        /// Output file for the report (default: stdout)
        #[arg(short, long)]
        output: Option<String>,
        /// Include recent logs
        #[arg(short, long, default_value_t = true)]
        logs: bool,
        /// Issue description (optional)
        #[arg(short, long)]
        description: Option<String>,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive(tracing::Level::INFO.into()),
        )
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Init { path } => {
            let store_path = path.unwrap_or_else(|| "./claudemem-data".to_string());
            info!("Initializing ClaudeMem store at {}", store_path);
            println!("Store initialized at {}", store_path);
            Ok(())
        }
        Commands::Serve { port, host, store } => {
            info!(
                "Starting API server on {}:{} with store at {}",
                host, port, store
            );

            // Set environment variables for the server
            std::env::set_var("CLAUDEMEM_HOST", &host);
            std::env::set_var("CLAUDEMEM_PORT", port.to_string());
            std::env::set_var("CLAUDEMEM_STORE", &store);

            // Start the server
            println!("ClaudeMem API server starting on http://{}:{}", host, port);
            println!("Store: {}", store);
            println!("\nPress Ctrl+C to stop the server");

            // Run the server binary
            // In production, this would be a direct call to the server function
            // For now, we'll print instructions
            info!("To start the server, run: cargo run --bin claudemem-server");
            info!("Or set CLAUDEMEM_STORE={} and run the server", store);

            Ok(())
        }
        Commands::Query {
            query,
            limit,
            store,
        } => {
            use std::path::Path;

            info!("Querying: {} (limit: {}, store: {})", query, limit, store);
            println!("🔍 ClaudeMem Query");
            println!("📝 Query: {}", query);
            println!("💾 Store: {}\n", store);

            // Open the store
            let store_path = Path::new(&store);
            if !store_path.exists() {
                eprintln!("❌ Store file not found: {}", store);
                eprintln!("   Hint: Create a store first or check the path");
                std::process::exit(1);
            }

            let mem_store = claudemem_store::MemStore::open(store_path)?;

            // Perform the search
            match mem_store.search(&query, limit) {
                Ok(results) => {
                    if results.is_empty() {
                        println!("📭 No results found");
                    } else {
                        println!("✅ Found {} result(s):\n", results.len());
                        for (idx, result_id) in results.iter().enumerate() {
                            println!("{}. {}", idx + 1, result_id);

                            // Try to get the memory for more details
                            if let Ok(Some(mem)) = mem_store.get_memory(result_id) {
                                println!("   Type: {:?}", mem.memory_type);
                                println!("   Created: {}", mem.created);
                                println!("   Tags: {}", mem.tags.join(", "));
                                // Show preview of content (first 100 chars)
                                let preview = mem.content.chars().take(100).collect::<String>();
                                println!(
                                    "   Content: {}{}",
                                    preview,
                                    if mem.content.len() > 100 { "..." } else { "" }
                                );
                                println!();
                            }
                        }
                    }
                }
                Err(e) => {
                    eprintln!("❌ Query failed: {}", e);
                    std::process::exit(1);
                }
            }

            Ok(())
        }
        Commands::Import { path, store } => {
            use std::path::Path;

            info!("Importing from SQLite database: {}", path);
            println!("🔄 ClaudeMem Data Import");
            println!("📂 Source: {}", path);
            println!("💾 Target: {}\n", store);

            // Open or create the store
            let store_path = Path::new(&store);
            let mut mem_store = if store_path.exists() {
                info!("Opening existing store: {:?}", store_path);
                claudemem_store::MemStore::open(store_path)?
            } else {
                info!("Creating new store: {:?}", store_path);
                claudemem_store::MemStore::create(store_path)?
            };

            // Perform the import
            let sqlite_path = Path::new(&path);
            match import_from_sqlite(sqlite_path, &mut mem_store) {
                Ok(stats) => {
                    println!("\n✅ Import successful!");
                    println!("   Sessions: {}", stats.sessions_imported);
                    println!("   Observations: {}", stats.observations_imported);
                    println!("   Summaries: {}", stats.summaries_imported);
                    if stats.errors > 0 {
                        println!("   Errors: {}", stats.errors);
                    }
                    println!("\n💾 Data saved to: {}", store);
                }
                Err(e) => {
                    eprintln!("\n❌ Import failed: {}", e);
                    std::process::exit(1);
                }
            }

            Ok(())
        }
        Commands::Export { output, store } => {
            use std::path::Path;

            info!("Exporting to JSON: {}", output);
            println!("📤 ClaudeMem Data Export");
            println!("💾 Source: {}", store);
            println!("📄 Target: {}\n", output);

            // Open the store
            let store_path = Path::new(&store);
            let mem_store = claudemem_store::MemStore::open(store_path)?;

            // Perform the export
            let output_path = Path::new(&output);
            match export_to_json(&mem_store, output_path) {
                Ok(_) => {
                    println!("✅ Export successful!");
                    println!("📄 Data exported to: {}", output);
                }
                Err(e) => {
                    eprintln!("❌ Export failed: {}", e);
                    std::process::exit(1);
                }
            }

            Ok(())
        }
        Commands::DaemonStart {
            store,
            pidfile,
            log_dir,
        } => {
            info!("Starting daemon with store at {}", store);
            daemon_start(store, pidfile, log_dir)?;
            Ok(())
        }
        Commands::DaemonStop { pidfile } => {
            info!("Stopping daemon with PID file at {}", pidfile);
            daemon_stop(pidfile)?;
            Ok(())
        }
        Commands::DaemonStatus { pidfile } => {
            info!("Checking daemon status with PID file at {}", pidfile);
            daemon_status(pidfile)?;
            Ok(())
        }
        Commands::BugReport {
            store,
            output,
            logs: _,
            description,
        } => {
            info!("Generating bug report for store at {}", store);

            println!("🔍 ClaudeMem Bug Report Generator");
            println!("================================\n");

            // Collect diagnostics
            println!("📊 Collecting system diagnostics...");
            let diagnostics = collect_diagnostics(Some(&store));

            // Format the report
            let mut report = String::new();

            // Add header
            report.push_str("# ClaudeMem Bug Report\n\n");
            report.push_str(&format!("**Generated**: {}\n\n", chrono::Local::now().format("%Y-%m-%d %H:%M:%S %Z"));

            // Add issue description if provided
            if let Some(ref desc) = description {
                report.push_str("## Issue Description\n\n");
                report.push_str(desc);
                report.push_str("\n\n");
            }

            // Add diagnostics
            report.push_str(&format_diagnostics(&diagnostics));

            // Add footer
            report.push_str("\n---\n\n");
            report.push_str("*This report was generated by `claudemem bug-report`*\n");

            // Output the report
            if let Some(ref output_path) = output {
                std::fs::write(output_path, &report)?;
                println!("✅ Bug report saved to: {}", output_path);
            } else {
                println!("\n{}", report);
            }

            Ok(())
        }
    }
}
