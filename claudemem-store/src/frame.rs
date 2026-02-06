//! Frame compression and storage
//!
//! Frames are compressed using zstd before storage.

use std::io::{Read, Write};
use zstd::stream::read::Decoder as ZstdDecoder;
use zstd::stream::write::Encoder as ZstdEncoder;

/// Compressed frame
#[derive(Debug, Clone)]
pub struct Frame {
    /// Compressed data
    pub data: Vec<u8>,
    /// Original size
    pub original_size: usize,
    /// Compressed size
    pub compressed_size: usize,
}

impl Frame {
    /// Create a new compressed frame
    pub fn compress(data: &[u8], level: i32) -> anyhow::Result<Self> {
        let mut encoder = ZstdEncoder::new(Vec::new(), level)?;
        encoder.write_all(data)?;
        let compressed = encoder.finish()?;
        let compressed_size = compressed.len();

        Ok(Self {
            data: compressed,
            original_size: data.len(),
            compressed_size,
        })
    }

    /// Decompress the frame
    pub fn decompress(&self) -> anyhow::Result<Vec<u8>> {
        let mut decoder = ZstdDecoder::new(&self.data[..])?;
        let mut decompressed = Vec::new();
        decoder.read_to_end(&mut decompressed)?;
        Ok(decompressed)
    }

    /// Compression ratio
    pub fn compression_ratio(&self) -> f64 {
        if self.original_size == 0 {
            0.0
        } else {
            (self.compressed_size as f64) / (self.original_size as f64)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_compress_decompress() {
        let data = b"Hello, world! This is a test data that should compress well. ".repeat(100);
        let frame = Frame::compress(&data, 3).unwrap();

        assert!(frame.compressed_size < frame.original_size);
        assert!(frame.compression_ratio() < 1.0);

        let decompressed = frame.decompress().unwrap();
        assert_eq!(decompressed, data);
    }
}
