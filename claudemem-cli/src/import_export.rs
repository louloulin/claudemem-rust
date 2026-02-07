//! Data import/export functionality
//!
//! This module provides tools for importing data from various sources
//! and exporting data for backup or migration purposes.

use anyhow::{Context, Result};
use indicatif::{ProgressBar, ProgressStyle};
use rusqlite::Connection;
use std::path::Path;
use tracing::{debug, info, warn};

use claudemem_core::{Observation, ObservationType, Session, Summary};
use claudemem_store::MemStore;

/// Import statistics
#[derive(Debug, Clone)]
pub struct ImportStats {
    pub sessions_imported: usize,
    pub observations_imported: usize,
    pub summaries_imported: usize,
    pub errors: usize,
}

/// Import data from a SQLite database (TypeScript claude-mem format)
pub fn import_from_sqlite(sqlite_path: &Path, store: &mut MemStore) -> Result<ImportStats> {
    info!("Opening SQLite database: {:?}", sqlite_path);

    // Check if database exists
    if !sqlite_path.exists() {
        return Err(anyhow::anyhow!(
            "SQLite database not found: {:?}",
            sqlite_path
        ));
    }

    // Create backup before migration
    let backup_path = sqlite_path.with_extension("db.backup");
    info!("Creating backup at: {:?}", backup_path);
    std::fs::copy(sqlite_path, &backup_path).context("Failed to create backup")?;
    info!("Backup created successfully");

    // Connect to database
    let conn = Connection::open(sqlite_path).context("Failed to open SQLite database")?;

    // Try to enable WAL mode for better read concurrency (optional)
    if let Err(e) = conn.execute("PRAGMA journal_mode=WAL", []) {
        debug!("Could not enable WAL mode (non-critical): {}", e);
    }

    let mut stats = ImportStats {
        sessions_imported: 0,
        observations_imported: 0,
        summaries_imported: 0,
        errors: 0,
    };

    // Import sessions
    info!("Importing sessions...");
    match import_sessions(&conn, store, &mut stats) {
        Ok(_) => info!("Sessions imported: {}", stats.sessions_imported),
        Err(e) => {
            warn!("Failed to import sessions: {}", e);
            stats.errors += 1;
        }
    }

    // Import observations
    info!("Importing observations...");
    match import_observations(&conn, store, &mut stats) {
        Ok(_) => info!("Observations imported: {}", stats.observations_imported),
        Err(e) => {
            warn!("Failed to import observations: {}", e);
            stats.errors += 1;
        }
    }

    // Import summaries
    info!("Importing summaries...");
    match import_summaries(&conn, store, &mut stats) {
        Ok(_) => info!("Summaries imported: {}", stats.summaries_imported),
        Err(e) => {
            warn!("Failed to import summaries: {}", e);
            stats.errors += 1;
        }
    }

    // Flush WAL to ensure data durability
    store
        .flush_wal()
        .context("Failed to flush WAL after import")?;

    info!("Import complete: {:?}", stats);

    Ok(stats)
}

/// Import sessions from SQLite
fn import_sessions(conn: &Connection, store: &mut MemStore, stats: &mut ImportStats) -> Result<()> {
    let mut stmt =
        conn.prepare("SELECT id, project, user_prompt, created_at, updated_at FROM sessions")?;

    // Count sessions by executing a count query
    let count: usize = conn.query_row("SELECT COUNT(*) FROM sessions", [], |row| row.get(0))?;

    let pb = ProgressBar::new(count as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} {msg}")
            .unwrap()
            .progress_chars("##>-"),
    );

    let session_iter = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,         // id
            row.get::<_, String>(1)?,         // project
            row.get::<_, Option<String>>(2)?, // user_prompt
            row.get::<_, String>(3)?,         // created_at
            row.get::<_, String>(4)?,         // updated_at
        ))
    })?;

    for session_result in session_iter {
        match session_result {
            Ok((id, project, user_prompt, created_at, _updated_at)) => {
                debug!("Importing session: {}", id);

                // Parse timestamp
                let started = chrono::DateTime::parse_from_rfc3339(&created_at)
                    .map(|dt| dt.with_timezone(&chrono::Utc))
                    .unwrap_or_else(|_| chrono::Utc::now());

                // Create session object
                let session = Session {
                    id: id.clone(),
                    project,
                    user_prompt: user_prompt.unwrap_or_default(),
                    started_at: started,
                    ended_at: None,       // Active sessions
                    observation_count: 0, // Will be updated
                    memory_session_id: None,
                };

                // Store the session
                if let Err(e) = store.store_session(session) {
                    warn!("Failed to store session {}: {}", id, e);
                    stats.errors += 1;
                } else {
                    stats.sessions_imported += 1;
                }

                pb.inc(1);
                pb.set_message(format!("Imported session {}", id));
            }
            Err(e) => {
                warn!("Failed to read session: {}", e);
                stats.errors += 1;
            }
        }
    }

    pb.finish_with_message("Sessions import complete");
    Ok(())
}

/// Import observations from SQLite
fn import_observations(
    conn: &Connection,
    store: &mut MemStore,
    stats: &mut ImportStats,
) -> Result<()> {
    let mut stmt = conn.prepare(
        "SELECT id, session_id, timestamp, role, content, metadata
         FROM observations",
    )?;

    // Count observations
    let count: usize = conn.query_row("SELECT COUNT(*) FROM observations", [], |row| row.get(0))?;

    let pb = ProgressBar::new(count as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} {msg}")
            .unwrap()
            .progress_chars("##>-"),
    );

    let obs_iter = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,         // id
            row.get::<_, String>(1)?,         // session_id
            row.get::<_, String>(2)?,         // timestamp
            row.get::<_, String>(3)?,         // role
            row.get::<_, String>(4)?,         // content
            row.get::<_, Option<String>>(5)?, // metadata
        ))
    })?;

    for obs_result in obs_iter {
        match obs_result {
            Ok((id, session_id, timestamp, role, content, metadata)) => {
                debug!("Importing observation: {}", id);

                // Parse timestamp
                let ts = chrono::DateTime::parse_from_rfc3339(&timestamp)
                    .map(|dt| dt.with_timezone(&chrono::Utc))
                    .unwrap_or_else(|_| chrono::Utc::now());

                // Parse metadata
                let metadata_obj = metadata
                    .and_then(|m| serde_json::from_str(&m).ok())
                    .unwrap_or_default();

                // Map role string to ObservationType
                let observation_type = match role.to_lowercase().as_str() {
                    "tool_use" | "tooluse" => ObservationType::ToolUse,
                    "user" | "user_message" => ObservationType::UserMessage,
                    "assistant" | "assistant_message" => ObservationType::AssistantMessage,
                    "system" | "system_event" => ObservationType::SystemEvent,
                    _ => ObservationType::SystemEvent,
                };

                // Create observation
                let observation = Observation {
                    id: id.clone(),
                    session_id: session_id.clone(),
                    timestamp: ts,
                    observation_type,
                    content,
                    metadata: metadata_obj,
                    embeddings: None, // Embeddings not in SQLite schema
                    tags: Vec::new(),
                };

                // Store the observation
                if let Err(e) = store.store_observation(observation) {
                    warn!("Failed to store observation {}: {}", id, e);
                    stats.errors += 1;
                } else {
                    stats.observations_imported += 1;
                }

                pb.inc(1);
                pb.set_message(format!("Imported observation {}", id));
            }
            Err(e) => {
                warn!("Failed to read observation: {}", e);
                stats.errors += 1;
            }
        }
    }

    pb.finish_with_message("Observations import complete");
    Ok(())
}

/// Import summaries from SQLite
fn import_summaries(
    conn: &Connection,
    store: &mut MemStore,
    stats: &mut ImportStats,
) -> Result<()> {
    let mut stmt = conn.prepare(
        "SELECT id, session_id, created_at, summary, metadata
         FROM summaries",
    )?;

    // Count summaries
    let count: usize = conn.query_row("SELECT COUNT(*) FROM summaries", [], |row| row.get(0))?;

    let pb = ProgressBar::new(count as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} {msg}")
            .unwrap()
            .progress_chars("##>-"),
    );

    let summary_iter = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,         // id
            row.get::<_, String>(1)?,         // session_id
            row.get::<_, String>(2)?,         // created_at
            row.get::<_, String>(3)?,         // content (was "summary")
            row.get::<_, Option<String>>(4)?, // key_points JSON (was "metadata")
        ))
    })?;

    for summary_result in summary_iter {
        match summary_result {
            Ok((id, session_id, created_at, content, key_points_json)) => {
                debug!("Importing summary: {}", id);

                // Parse timestamp
                let created = chrono::DateTime::parse_from_rfc3339(&created_at)
                    .map(|dt| dt.with_timezone(&chrono::Utc))
                    .unwrap_or_else(|_| chrono::Utc::now());

                // Parse key_points from JSON (expecting array of strings)
                let key_points: Vec<String> = key_points_json
                    .and_then(|kp| serde_json::from_str(&kp).ok())
                    .unwrap_or_default();

                // Create summary
                let summary_obj = Summary {
                    id: id.clone(),
                    session_id: session_id.clone(),
                    created_at: created,
                    content,
                    key_points,
                    tags: Vec::new(), // Will be extracted from metadata if needed
                    observation_ids: Vec::new(), // Will be populated if available
                };

                // Store the summary
                if let Err(e) = store.store_summary(summary_obj) {
                    warn!("Failed to store summary {}: {}", id, e);
                    stats.errors += 1;
                } else {
                    stats.summaries_imported += 1;
                }

                pb.inc(1);
                pb.set_message(format!("Imported summary {}", id));
            }
            Err(e) => {
                warn!("Failed to read summary: {}", e);
                stats.errors += 1;
            }
        }
    }

    pb.finish_with_message("Summaries import complete");
    Ok(())
}

/// Export data to JSON format
pub fn export_to_json(_store: &MemStore, output_path: &Path) -> Result<()> {
    info!("Exporting data to JSON: {:?}", output_path);

    // Create export directory if needed
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent).context("Failed to create export directory")?;
    }

    // TODO: Implement actual export once MemStore has query methods
    // For now, create a placeholder JSON structure
    let export_data = serde_json::json!({
        "version": "1.0",
        "exported_at": chrono::Utc::now().to_rfc3339(),
        "sessions": [],
        "observations": [],
        "summaries": []
    });

    std::fs::write(output_path, serde_json::to_string_pretty(&export_data)?)
        .context("Failed to write export file")?;

    info!("Export complete: {:?}", output_path);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_import_stats_creation() {
        let stats = ImportStats {
            sessions_imported: 10,
            observations_imported: 100,
            summaries_imported: 5,
            errors: 0,
        };

        assert_eq!(stats.sessions_imported, 10);
        assert_eq!(stats.observations_imported, 100);
        assert_eq!(stats.summaries_imported, 5);
        assert_eq!(stats.errors, 0);
    }
}
