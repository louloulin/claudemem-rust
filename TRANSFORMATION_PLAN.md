# Transformation Plan: claudemem-rust

## Overview

This plan implements the **real gaps** identified in `REAL_GAP_ANALYSIS.md`. We focus on **Phase 1** (Core Completeness) as the highest-impact, lowest-effort improvements.

**Phases:**
1. **Phase 1** (2-3 weeks): Core Completeness → v0.2.0
2. **Phase 2** (4-6 weeks): Web UI → v0.3.0
3. **Phase 3** (3-4 weeks): Search Enhancement → v0.4.0
4. **Phase 4** (2-3 weeks): AI Integration → v0.5.0
5. **Phase 5** (2 weeks): Production → v1.0.0

---

## Phase 1: Core Completeness (v0.2.0)

**Goal:** Achieve 95% functional parity for core MCP + storage

**Timeline:** 2-3 weeks

### 1.1 Add UserPromptSubmit Hook (P0 - 2-3 hours)

**Problem:** The Rust implementation is missing the `UserPromptSubmit` hook that exists in TypeScript.

**Implementation:**

```rust
// In claudemem-plugin/src/hooks.rs (new file)
pub struct UserPromptSubmitHook {
    daemon_client: DaemonClient,
}

impl UserPromptSubmitHook {
    pub async fn execute(&self, input: UserPromptInput) -> Result<HookResponse> {
        // Parse user prompt from stdin
        // Extract context, project, session info
        // Send to daemon for context injection
        // Return any context to prepend
    }
}

pub struct UserPromptInput {
    pub session_id: String,
    pub project: Option<String>,
    pub user_prompt: String,
    pub context: Option<String>,
}
```

**Steps:**
1. Create `claudemem-plugin/src/hooks/user_prompt_submit.rs`
2. Add hook to `main.rs` match statement
3. Update `hooks.json` to include new hook
4. Create wrapper script `claudemem-plugin-user-prompt-submit.sh`
5. Test with Claude Code integration

**Acceptance Criteria:**
- [ ] Hook receives user prompt data via stdin
- [ ] Hook can query daemon for relevant context
- [ ] Hook returns context to prepend to prompt
- [ ] Integration test passes with sample data

---

### 1.2 Enhanced CLI Commands (P1 - 3-5 days)

#### 1.2.1 Add `backup` Command

```rust
// In claudemem-cli/src/commands/backup.rs
pub struct BackupCommand {
    store_path: PathBuf,
    backup_dir: PathBuf,
}

impl BackupCommand {
    pub fn execute(&self) -> Result<()> {
        // 1. Check if daemon is running (pause if needed)
        // 2. Copy store.cmem to backup location
        // 3. Copy WAL file if exists
        // 4. Create metadata file with timestamp
        // 5. Optionally compress backup
        // 6. Resume daemon if paused

        let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
        let backup_name = format!("claudemem_backup_{}", timestamp);
        let backup_path = self.backup_dir.join(&backup_name);

        fs::create_dir_all(&backup_path)?;

        // Copy store file
        let store_backup = backup_path.join("store.cmem");
        fs::copy(&self.store_path, store_backup)?;

        // Copy WAL if exists
        let wal_path = self.store_path.with_extension("wal");
        if wal_path.exists() {
            let wal_backup = backup_path.join("store.wal");
            fs::copy(&wal_path, wal_backup)?;
        }

        // Create metadata
        let metadata = json!({
            "timestamp": timestamp.to_string(),
            "version": env!("CARGO_PKG_VERSION"),
            "store_size": fs::metadata(&self.store_path)?.len(),
        });

        let meta_path = backup_path.join("metadata.json");
        fs::write(meta_path, serde_json::to_string_pretty(&metadata)?)?;

        println!("✅ Backup created: {}", backup_path.display());

        Ok(())
    }
}
```

#### 1.2.2 Add `import`/`export` Commands

```rust
// In claudemem-cli/src/commands/export.rs
pub struct ExportCommand {
    format: ExportFormat,
    output: PathBuf,
    filter: Option<ExportFilter>,
}

pub enum ExportFormat {
    Json,
    Jsonl,
    Markdown,
    Csv,
}

impl ExportCommand {
    pub fn execute(&self, store: &MemStore) -> Result<()> {
        match self.format {
            ExportFormat::Json => self.export_json(store),
            ExportFormat::Jsonl => self.export_jsonl(store),
            ExportFormat::Markdown => self.export_markdown(store),
            ExportFormat::Csv => self.export_csv(store),
        }
    }

    fn export_json(&self, store: &MemStore) -> Result<()> {
        let sessions = store.list_sessions(None, None)?;
        let mut export = ExportData {
            version: "1.0".to_string(),
            exported_at: Utc::now(),
            sessions: Vec::new(),
        };

        for session in sessions {
            let observations = store.get_observations(&session.id)?;
            export.sessions.push(ExportedSession {
                session,
                observations,
            });
        }

        fs::write(&self.output, serde_json::to_string_pretty(&export)?)?;
        println!("✅ Exported {} sessions to {}", export.sessions.len(), self.output.display());
        Ok(())
    }

    // ... similar for other formats
}
```

#### 1.2.3 Enhanced `config` Command

```rust
// In claudemem-cli/src/commands/config.rs
pub struct ConfigCommand {
    action: ConfigAction,
}

pub enum ConfigAction {
    Get { key: String },
    Set { key: String, value: String },
    List,
    Edit,
    Validate,
    Reset,
}

impl ConfigCommand {
    pub fn execute(&self) -> Result<()> {
        let config_path = get_config_path()?;

        match &self.action {
            ConfigAction::Get { key } => {
                let config = load_config(&config_path)?;
                if let Some(value) = get_nested_value(&config, key) {
                    println!("{} = {}", key, value);
                } else {
                    return Err(anyhow!("Config key not found: {}", key));
                }
            }

            ConfigAction::Set { key, value } => {
                let mut config = load_config(&config_path)?;
                set_nested_value(&mut config, key, value.clone())?;
                save_config(&config_path, &config)?;
                println!("✅ Set {} = {}", key, value);
            }

            ConfigAction::List => {
                let config = load_config(&config_path)?;
                println!("Current configuration ({}):", config_path.display());
                print_config_tree(&config, "");
            }

            ConfigAction::Edit => {
                let editor = env::var("EDITOR").unwrap_or_else(|| "vi".to_string());
                let status = Command::new(&editor)
                    .arg(&config_path)
                    .status()?;
                if !status.success() {
                    return Err(anyhow!("Editor exited with error"));
                }
                // Validate after edit
                let _ = load_config(&config_path)?;
                println!("✅ Configuration updated and validated");
            }

            ConfigAction::Validate => {
                match load_config(&config_path) {
                    Ok(_) => println!("✅ Configuration is valid"),
                    Err(e) => {
                        eprintln!("❌ Configuration error: {}", e);
                        return Err(e);
                    }
                }
            }

            ConfigAction::Reset => {
                println!("⚠️  This will reset configuration to defaults");
                print!("Are you sure? [y/N]: ");
                io::stdout().flush()?;

                let mut input = String::new();
                io::stdin().read_line(&mut input)?;

                if input.trim().to_lowercase() == "y" {
                    let default_config = create_default_config()?;
                    save_config(&config_path, &default_config)?;
                    println!("✅ Configuration reset to defaults");
                } else {
                    println!("Cancelled");
                }
            }
        }

        Ok(())
    }
}
```

---

### 1.3 Configuration File Improvements (P1 - 2-3 days)

Already exists: `claudemem-daemon/src/config.rs`

**Enhancements needed:**

1. **Hot-reload support**
```rust
// Add to config.rs
pub struct ConfigWatcher {
    watcher: RecommendedWatcher,
    config_path: PathBuf,
}

impl ConfigWatcher {
    pub fn watch<F>(path: PathBuf, on_change: F) -> Result<Self>
    where F: Fn(Config) + Send + 'static {
        let (tx, rx) = channel();
        let mut watcher = watcher(tx, Duration::from_secs(2))?;
        watcher.watch(&path, RecursiveMode::NonRecursive)?;

        let config_path = path.clone();
        thread::spawn(move || {
            loop {
                match rx.recv() {
                    Ok(event) => {
                        if event.path == Some(config_path.clone()) {
                            match Config::load(&config_path) {
                                Ok(config) => on_change(config),
                                Err(e) => eprintln!("Config reload error: {}", e),
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Watch error: {}", e);
                        break;
                    }
                }
            }
        });

        Ok(Self { watcher, config_path })
    }
}
```

2. **Environment variable interpolation**
```rust
// Add to config parsing
fn interpolate_env_vars(value: &str) -> String {
    let re = Regex::new(r"\$\{?([A-Za-z_][A-Za-z0-9_]*)\}?").unwrap();
    re.replace_all(value, |caps: &regex::Captures| {
        let var_name = &caps[1];
        env::var(var_name).unwrap_or_else(|_| caps[0].to_string())
    }).to_string()
}
```

3. **Validation schema**
```rust
impl Config {
    pub fn validate(&self) -> Result<()> {
        // Validate daemon config
        if let Some(daemon) = &self.daemon {
            if daemon.port == 0 {
                return Err(anyhow!("Daemon port cannot be 0"));
            }
            if daemon.max_connections == 0 {
                return Err(anyhow!("max_connections cannot be 0"));
            }
        }

        // Validate logging config
        if let Some(logging) = &self.logging {
            match logging.level.as_str() {
                "trace" | "debug" | "info" | "warn" | "error" => {},
                _ => return Err(anyhow!("Invalid log level: {}", logging.level)),
            }
        }

        // Validate API config
        if let Some(api) = &self.api {
            if api.timeout_ms == 0 {
                return Err(anyhow!("API timeout cannot be 0"));
            }
        }

        Ok(())
    }
}
```

---

### 1.4 Testing & Documentation (P1 - 2-3 days)

**Integration Tests:**
```rust
// tests/integration/cli_tests.rs
#[tokio::test]
async fn test_backup_command() {
    let temp_dir = TempDir::new().unwrap();
    let store_path = temp_dir.path().join("test.cmem");

    // Create a store with some data
    let store = MemStore::create(&store_path).unwrap();
    store.remember(...).unwrap();
    drop(store);

    // Run backup command
    let backup_dir = temp_dir.path().join("backups");
    let output = Command::cargo_bin("claudemem")
        .unwrap()
        .arg("backup")
        .arg("--output")
        .arg(&backup_dir)
        .arg("--store")
        .arg(&store_path)
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());

    // Verify backup was created
    let backups: Vec<_> = fs::read_dir(&backup_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .collect();
    assert_eq!(backups.len(), 1);
}
```

---

## Phase 2: Web UI (v0.3.0) - Outline

See `TRANSFORMATION_PLAN_UI.md` for detailed Web UI plan.

**Key Decision:** React + WASM vs TUI

**Recommendation:** Start with **TUI (ratatui)** for faster implementation, then add **React + WASM** later.

---

## Implementation Priority

### This Week (Immediate)
1. ✅ UserPromptSubmit hook (2-3 hours)
2. ✅ Enhanced `config` command (1 day)
3. ✅ `backup` command (1 day)
4. ✅ Config file validation (1/2 day)

### Next Week
5. ⬜ `import`/`export` commands
6. ⬜ Hot-reload for config
7. ⬜ Integration tests
8. ⬜ Documentation updates

### Week 3-4 (Phase 1 Completion)
9. ⬜ Log rotation improvements
10. ⬜ CLI polish
11. ⬜ Release v0.2.0

---

## Success Metrics

| Metric | Current | v0.2.0 Target |
|--------|---------|---------------|
| Core Feature Parity | 85% | 95% |
| CLI Command Coverage | 60% | 85% |
| Config Management | 60% | 90% |
| Test Coverage | 70% | 80% |
| Documentation | 60% | 80% |

---

*Document Version: 1.0*
*Last Updated: 2024*
