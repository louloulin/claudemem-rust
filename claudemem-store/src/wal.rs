//! Write-Ahead Log implementation
//!
//! Provides durable, append-only log for crash recovery.

use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use tracing::{debug, info};

/// WAL entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalEntry {
    /// Sequence number
    pub seq: u64,
    /// Entry type
    pub entry_type: WalEntryType,
    /// Data payload
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WalEntryType {
    /// Begin transaction
    Begin,
    /// Frame write
    Frame { id: String },
    /// Commit transaction
    Commit,
    /// Rollback transaction
    Rollback,
}

/// Write-Ahead Log
pub struct Wal {
    path: PathBuf,
    file: File,
    next_seq: u64,
}

impl Wal {
    /// Open or create WAL at the given path
    pub fn open<P: AsRef<Path>>(path: P) -> anyhow::Result<Self> {
        let path = path.as_ref().to_path_buf();
        let file = OpenOptions::new()
            .read(true)
            .create(true)
            .append(true)
            .open(&path)?;

        // Read existing entries to find next sequence number
        let reader = BufReader::new(&file);
        let mut next_seq = 0u64;
        for line in reader.lines().map_while(Result::ok) {
            if let Ok(entry) = serde_json::from_str::<WalEntry>(&line) {
                next_seq = entry.seq + 1;
            }
        }

        info!("WAL opened at {:?}, next_seq={}", path, next_seq);
        Ok(Self {
            path,
            file,
            next_seq,
        })
    }

    /// Append an entry to the WAL
    pub fn append(&mut self, entry_type: WalEntryType, data: Vec<u8>) -> anyhow::Result<u64> {
        let entry = WalEntry {
            seq: self.next_seq,
            entry_type,
            data,
        };

        let json = serde_json::to_string(&entry)?;
        writeln!(self.file, "{}", json)?;
        self.file.sync_all()?;
        debug!("WAL appended seq={}", entry.seq);

        let seq = self.next_seq;
        self.next_seq += 1;
        Ok(seq)
    }

    /// Replay WAL from the beginning
    pub fn replay(&self) -> anyhow::Result<Vec<WalEntry>> {
        let file = File::open(&self.path)?;
        let reader = BufReader::new(file);
        let mut entries = Vec::new();

        for line in reader.lines().map_while(Result::ok) {
            if let Ok(entry) = serde_json::from_str::<WalEntry>(&line) {
                entries.push(entry);
            }
        }

        info!("WAL replay: {} entries", entries.len());
        Ok(entries)
    }

    /// Truncate WAL (after successful checkpoint)
    pub fn truncate(&mut self) -> anyhow::Result<()> {
        std::fs::write(&self.path, b"")?;
        self.next_seq = 0;
        info!("WAL truncated at {:?}", self.path);
        Ok(())
    }

    /// Sync WAL to disk
    pub fn sync(&mut self) -> anyhow::Result<()> {
        self.file.sync_all()?;
        debug!("WAL synced to disk");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_wal_append_replay() {
        let dir = tempdir().unwrap();
        let wal_path = dir.path().join("test.wal");

        let mut wal = Wal::open(&wal_path).unwrap();
        wal.append(
            WalEntryType::Frame {
                id: "test-1".to_string(),
            },
            b"data".to_vec(),
        )
        .unwrap();
        wal.append(WalEntryType::Commit, vec![]).unwrap();

        let entries = wal.replay().unwrap();
        assert_eq!(entries.len(), 2);
    }
}
