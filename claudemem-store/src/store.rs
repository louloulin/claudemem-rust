//! Main storage API for .cmem files
//!
//! MemStore integrates all storage components:
//! - File header with metadata
//! - Write-Ahead Log for durability
//! - Frame compression
//! - Search indices (Tantivy + HNSW)

use anyhow::Result;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use tracing::{debug, info, warn};

use crate::{FileHeader, Frame, SearchEngine, Wal, HEADER_SIZE};
use claudemem_core::{Memory, Observation, Session, Summary};

/// Main storage engine for .cmem files
pub struct MemStore {
    #[allow(dead_code)]
    /// File path
    path: PathBuf,
    #[allow(dead_code)]
    /// File header
    header: FileHeader,
    /// Write-Ahead Log
    wal: Wal,
    /// Search engine
    search: SearchEngine,
    /// Open file handle
    file: File,
}

impl MemStore {
    /// Header magic number
    pub const MAGIC: &[u8; 4] = b"CMEM";
    /// Current version
    pub const VERSION: (u16, u16, u16) = (0, 1, 0);

    /// Create a new .cmem file
    pub fn create<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path = path.as_ref().to_path_buf();

        // Create parent directories if needed
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        // Create and initialize file
        let _file = File::create(&path)?;

        // Write initial header (placeholder)
        let header = FileHeader::new(Self::VERSION);
        let header_data = header.encode()?;
        let header_bytes = header_data.as_slice();

        // Pad to HEADER_SIZE
        let padding = HEADER_SIZE - header_bytes.len();
        std::fs::write(&path, {
            let mut data = header_bytes.to_vec();
            if padding > 0 {
                data.extend(vec![0u8; padding]);
            }
            data
        })?;

        info!("Created .cmem file at {:?}", path);

        // Reopen file for reading/writing
        let file = File::open(&path)?;

        // Initialize WAL
        let wal_path = path.with_extension("wal");
        let wal = Wal::open(&wal_path)?;

        // Initialize search engine
        let search_base = path.parent().unwrap_or(&path);
        let search = SearchEngine::new(search_base)?;

        Ok(Self {
            path,
            header,
            wal,
            search,
            file,
        })
    }

    /// Open an existing .cmem file
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path = path.as_ref().to_path_buf();

        if !path.exists() {
            return Err(anyhow::anyhow!("File does not exist: {:?}", path));
        }

        let file = File::open(&path)?;

        // Read header
        let mut reader = BufReader::new(&file);
        let mut header_bytes = vec![0u8; HEADER_SIZE];
        reader.read_exact(&mut header_bytes)?;
        let header = FileHeader::decode(&header_bytes)?;

        info!("Opened .cmem file at {:?}", path);

        // Initialize WAL
        let wal_path = path.with_extension("wal");
        let wal = Wal::open(&wal_path)?;

        // Check for crash recovery
        let entries = wal.replay()?;
        if !entries.is_empty() {
            warn!("Found {} WAL entries, recovering...", entries.len());
            // TODO: Implement recovery logic
        }

        // Initialize search engine
        let search_base = path.parent().unwrap_or(&path);
        let search = SearchEngine::new(search_base)?;

        Ok(Self {
            path,
            header,
            wal,
            search,
            file,
        })
    }

    /// Store a memory
    pub fn store_memory(&mut self, memory: &Memory) -> Result<String> {
        debug!("Storing memory: {}", memory.id);

        // Serialize memory
        let data = bincode::serialize(memory)?;

        // Compress
        let _frame = Frame::compress(&data, 3)?;

        // Write to WAL with actual serialized data
        self.wal.append(
            crate::wal::WalEntryType::Frame {
                id: memory.id.clone(),
            },
            data,
        )?;
        self.wal.append(crate::wal::WalEntryType::Commit, vec![])?;

        // Write to data segment (simplified - would use proper offset management)
        // TODO: Implement proper data segment writing

        // Index for search
        // TODO: Extract text and embedding for indexing

        Ok(memory.id.clone())
    }

    /// Retrieve a memory by ID
    pub fn get_memory(&self, id: &str) -> Result<Option<Memory>> {
        // Scan WAL entries to find the memory with matching ID
        let entries = self.wal.replay()?;

        for entry in entries.iter().rev() {
            // Only check Frame entries (which contain the actual data)
            if let crate::wal::WalEntryType::Frame { id: entry_id } = &entry.entry_type {
                if entry_id == id {
                    // Found matching entry, deserialize the memory
                    // Note: data is stored in bincode format
                    if let Ok(memory) = bincode::deserialize::<Memory>(&entry.data) {
                        debug!("Retrieved memory: {}", id);
                        return Ok(Some(memory));
                    }
                }
            }
        }

        debug!("Memory not found: {}", id);
        Ok(None)
    }

    /// Search memories
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<String>> {
        debug!("Searching: query={}, limit={}", query, limit);
        let results = self.search.search_text(query, limit)?;
        Ok(results.into_iter().map(|r| r.id).collect())
    }

    /// Vector search
    pub fn search_vector(&self, embedding: &[f32], limit: usize) -> Result<Vec<String>> {
        debug!("Vector search: dim={}, limit={}", embedding.len(), limit);
        let results = self.search.search_vector(embedding, limit)?;
        Ok(results.into_iter().map(|r| r.id).collect())
    }

    /// Hybrid search
    pub fn search_hybrid(
        &self,
        text_query: Option<&str>,
        embedding: Option<&[f32]>,
        limit: usize,
    ) -> Result<Vec<String>> {
        debug!(
            "Hybrid search: text={:?}, vec_dim={:?}, limit={}",
            text_query,
            embedding.map(|e| e.len()),
            limit
        );
        let results = self
            .search
            .search_hybrid(text_query, embedding, limit, 60.0)?;
        Ok(results.into_iter().map(|r| r.id).collect())
    }

    /// Flush all buffers
    pub fn flush(&mut self) -> Result<()> {
        self.file.sync_all()?;
        debug!("Flushed .cmem file");
        Ok(())
    }

    /// Flush WAL to ensure durability
    pub fn flush_wal(&mut self) -> Result<()> {
        self.wal.sync()?;
        debug!("Flushed WAL");
        Ok(())
    }

    /// Store a session
    pub fn store_session(&mut self, session: Session) -> Result<()> {
        debug!("Storing session: {}", session.id);

        // Serialize session
        let data = bincode::serialize(&session)?;

        // Write to WAL
        self.wal.append(
            crate::wal::WalEntryType::Frame {
                id: format!("session:{}", session.id),
            },
            data,
        )?;
        self.wal.append(crate::wal::WalEntryType::Commit, vec![])?;

        Ok(())
    }

    /// Store an observation
    pub fn store_observation(&mut self, observation: Observation) -> Result<()> {
        debug!("Storing observation: {}", observation.id);

        // Serialize observation
        let data = bincode::serialize(&observation)?;

        // Compress
        let _frame = Frame::compress(&data, 3)?;

        // Write to WAL
        self.wal.append(
            crate::wal::WalEntryType::Frame {
                id: format!("observation:{}", observation.id),
            },
            data,
        )?;
        self.wal.append(crate::wal::WalEntryType::Commit, vec![])?;

        Ok(())
    }

    /// Store a summary
    pub fn store_summary(&mut self, summary: Summary) -> Result<()> {
        debug!("Storing summary: {}", summary.id);

        // Serialize summary
        let data = bincode::serialize(&summary)?;

        // Write to WAL
        self.wal.append(
            crate::wal::WalEntryType::Frame {
                id: format!("summary:{}", summary.id),
            },
            data,
        )?;
        self.wal.append(crate::wal::WalEntryType::Commit, vec![])?;

        Ok(())
    }

    /// Get timeline for a session
    pub fn get_timeline(&self, session_id: &str) -> Result<Vec<Observation>> {
        // Scan WAL entries to find observations for this session
        let entries = self.wal.replay()?;
        let mut observations = Vec::new();

        for entry in entries.iter().rev() {
            // Check Frame entries for observations
            if let crate::wal::WalEntryType::Frame { id } = &entry.entry_type {
                // Observation IDs are prefixed with "observation:" or contain session info
                if id.starts_with("observation:") || id.contains(session_id) {
                    // Try to deserialize as Observation
                    if let Ok(obs) = bincode::deserialize::<Observation>(&entry.data) {
                        if obs.session_id == session_id {
                            observations.push(obs);
                        }
                    }
                }
            }
        }

        debug!(
            "Retrieved {} observations for session {}",
            observations.len(),
            session_id
        );
        Ok(observations)
    }

    /// Close the store
    pub fn close(mut self) -> Result<()> {
        self.flush()?;
        info!("Closed .cmem file");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_memstore_create() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.cmem");

        let store = MemStore::create(&path);
        assert!(store.is_ok());
        assert!(path.exists());
    }

    #[test]
    fn test_memstore_open() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.cmem");

        // Create
        let _store = MemStore::create(&path).unwrap();

        // Open
        let store2 = MemStore::open(&path);
        assert!(store2.is_ok());
    }

    #[test]
    fn test_memstore_store_memory() {
        use claudemem_core::MemoryType;

        let dir = tempdir().unwrap();
        let path = dir.path().join("test.cmem");

        let mut store = MemStore::create(&path).unwrap();

        let memory = Memory::new(MemoryType::Pattern, "Test content".to_string(), vec![]);

        let id = store.store_memory(&memory);
        assert!(id.is_ok());
    }

    #[test]
    fn test_get_memory_retrieval() {
        use claudemem_core::MemoryType;

        let dir = tempdir().unwrap();
        let path = dir.path().join("test.cmem");

        let mut store = MemStore::create(&path).unwrap();

        // Create and store a memory
        let memory = Memory::new(
            MemoryType::Pattern,
            "Test retrieval content".to_string(),
            vec!["test".to_string(), "retrieval".to_string()],
        );

        let id = store.store_memory(&memory).unwrap();
        assert_eq!(id, memory.id);

        // Retrieve it back
        let retrieved = store.get_memory(&id).unwrap();
        assert!(retrieved.is_some());

        let retrieved_mem = retrieved.unwrap();
        assert_eq!(retrieved_mem.id, memory.id);
        assert_eq!(retrieved_mem.content, memory.content);
        assert_eq!(retrieved_mem.memory_type, memory.memory_type);
        assert_eq!(retrieved_mem.tags, memory.tags);

        // Try to get non-existent memory
        let missing = store.get_memory("non-existent-id").unwrap();
        assert!(missing.is_none());
    }
}
