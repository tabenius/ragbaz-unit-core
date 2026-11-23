use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BlobError {
    #[error("io: {0}")]
    Io(String),
    #[error("checksum mismatch")]
    Checksum,
    #[error("not found")]
    NotFound,
}

pub trait BlobStore {
    fn put(&self, data: &[u8]) -> Result<(String, u64), BlobError>; // (sha256, size)
    fn get(&self, sha256: &str) -> Result<PathBuf, BlobError>;
    fn has(&self, sha256: &str, size: u64) -> bool;
}
