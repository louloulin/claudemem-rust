//! File header for .cmem format
//!
//! 4KB fixed-size header with:
//! - Magic number validation ("CMEM")
//! - Version checking
//! - BLAKE3 checksums
//! - Offset and size fields for all sections

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::mem;

/// Header size: 4KB
pub const HEADER_SIZE: usize = 4096;

/// Serde module for 4-byte arrays
mod serde_bytes_4 {
    use serde::{Deserializer, Serializer};

    pub fn serialize<S>(bytes: &[u8; 4], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serde_bytes::serialize(bytes, serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<[u8; 4], D::Error>
    where
        D: Deserializer<'de>,
    {
        let bytes: Vec<u8> = serde_bytes::deserialize(deserializer)?;
        bytes
            .try_into()
            .map_err(|_| serde::de::Error::custom("invalid byte array length (expected 4 bytes)"))
    }
}

/// Serde module for 32-byte arrays
mod serde_bytes_32 {
    use serde::{Deserializer, Serializer};

    pub fn serialize<S>(bytes: &[u8; 32], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serde_bytes::serialize(bytes, serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<[u8; 32], D::Error>
    where
        D: Deserializer<'de>,
    {
        let bytes: Vec<u8> = serde_bytes::deserialize(deserializer)?;
        bytes
            .try_into()
            .map_err(|_| serde::de::Error::custom("invalid byte array length (expected 32 bytes)"))
    }
}

/// File header for .cmem files
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileHeader {
    /// Magic number: "CMEM"
    #[serde(with = "serde_bytes_4")]
    pub magic: [u8; 4],
    /// Version (major, minor, patch)
    pub version: (u16, u16, u16),
    /// Header checksum (BLAKE3)
    #[serde(with = "serde_bytes_32")]
    pub header_checksum: [u8; 32],
    /// Header size (should be HEADER_SIZE)
    pub header_size: u64,
    /// WAL offset
    pub wal_offset: u64,
    /// WAL size
    pub wal_size: u64,
    /// Data segments offset
    pub data_offset: u64,
    /// Data segments size
    pub data_size: u64,
    /// Lexical index offset (Tantivy)
    pub lex_offset: u64,
    /// Lexical index size
    pub lex_size: u64,
    /// Vector index offset (HNSW)
    pub vec_offset: u64,
    /// Vector index size
    pub vec_size: u64,
    /// Time index offset
    pub time_offset: u64,
    /// Time index size
    pub time_size: u64,
    /// Table of Contents offset
    pub toc_offset: u64,
    /// Table of Contents size
    pub toc_size: u64,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last modified timestamp
    pub last_modified: DateTime<Utc>,
}

impl FileHeader {
    /// Create a new header
    pub fn new(version: (u16, u16, u16)) -> Self {
        let now = Utc::now();
        Self {
            magic: *b"CMEM",
            version,
            header_checksum: [0u8; 32],
            header_size: HEADER_SIZE as u64,
            wal_offset: HEADER_SIZE as u64,
            wal_size: 0,
            data_offset: 0,
            data_size: 0,
            lex_offset: 0,
            lex_size: 0,
            vec_offset: 0,
            vec_size: 0,
            time_offset: 0,
            time_size: 0,
            toc_offset: 0,
            toc_size: 0,
            created_at: now,
            last_modified: now,
        }
    }

    /// Validate the header
    pub fn validate(&self) -> Result<(), anyhow::Error> {
        // Check magic number
        if &self.magic != b"CMEM" {
            return Err(anyhow::anyhow!("Invalid magic number: {:?}", &self.magic));
        }

        // Check version compatibility
        if self.version.0 != 0 {
            return Err(anyhow::anyhow!(
                "Unsupported major version: {}",
                self.version.0
            ));
        }

        Ok(())
    }

    /// Compute header checksum (excluding the checksum field itself)
    pub fn compute_checksum(&self) -> [u8; 32] {
        // Create a copy with zero checksum
        let mut header_copy = self.clone();
        header_copy.header_checksum = [0u8; 32];

        // Serialize and hash
        let encoded = bincode::serialize(&header_copy).unwrap();
        let hash = blake3::hash(&encoded);
        *hash.as_bytes()
    }

    /// Update the checksum
    pub fn update_checksum(&mut self) {
        self.header_checksum = self.compute_checksum();
    }

    /// Verify the checksum
    pub fn verify_checksum(&self) -> bool {
        self.compute_checksum() == self.header_checksum
    }

    /// Encode header to bytes
    pub fn encode(&self) -> anyhow::Result<Vec<u8>> {
        let mut header = self.clone();
        header.update_checksum();

        let encoded = bincode::serialize(&header)?;
        if encoded.len() > HEADER_SIZE {
            return Err(anyhow::anyhow!(
                "Header too large: {} bytes (max {})",
                encoded.len(),
                HEADER_SIZE
            ));
        }

        Ok(encoded)
    }

    /// Decode header from bytes
    pub fn decode(data: &[u8]) -> anyhow::Result<Self> {
        if data.len() < mem::size_of::<Self>() {
            return Err(anyhow::anyhow!(
                "Header data too small: {} bytes",
                data.len()
            ));
        }

        let header: FileHeader = bincode::deserialize(data)?;

        // Validate
        header.validate()?;

        // Verify checksum
        if !header.verify_checksum() {
            return Err(anyhow::anyhow!("Header checksum verification failed"));
        }

        Ok(header)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_creation() {
        let header = FileHeader::new((0, 1, 0));
        assert_eq!(&header.magic, b"CMEM");
        assert_eq!(header.version, (0, 1, 0));
        assert_eq!(header.header_size, HEADER_SIZE as u64);
    }

    #[test]
    fn test_header_validation() {
        let mut header = FileHeader::new((0, 1, 0));
        assert!(header.validate().is_ok());

        // Invalid magic
        header.magic = *b"BAD!";
        assert!(header.validate().is_err());

        // Restore magic
        header.magic = *b"CMEM";

        // Invalid version
        header.version = (1, 0, 0);
        assert!(header.validate().is_err());
    }

    #[test]
    fn test_header_checksum() {
        let mut header = FileHeader::new((0, 1, 0));
        header.update_checksum();

        assert!(header.verify_checksum());

        // Corrupt checksum
        header.header_checksum[0] = header.header_checksum[0].wrapping_add(1);
        assert!(!header.verify_checksum());
    }

    #[test]
    fn test_header_encode_decode() {
        let header = FileHeader::new((0, 1, 0));

        let encoded = header.encode().unwrap();
        assert!(encoded.len() <= HEADER_SIZE);

        let decoded = FileHeader::decode(&encoded).unwrap();
        assert_eq!(header.magic, decoded.magic);
        assert_eq!(header.version, decoded.version);
        assert!(decoded.verify_checksum());
    }

    #[test]
    fn test_header_checksum_computation() {
        let header1 = FileHeader::new((0, 1, 0));
        let checksum1 = header1.compute_checksum();

        let mut header2 = FileHeader::new((0, 1, 0));
        header2.wal_size = 12345;
        let checksum2 = header2.compute_checksum();

        // Different data should produce different checksums
        assert_ne!(checksum1, checksum2);
    }
}
