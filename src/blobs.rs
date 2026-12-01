use std::ops::Range;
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
    #[error("invalid request: {0}")]
    Invalid(String),
}

/// Native blob storage that hands out filesystem paths.
pub trait BlobStore {
    fn put(&self, data: &[u8]) -> Result<(String, u64), BlobError>; // (sha256, size)
    /// A local path: meaningful on native hosts only. Portable code uses
    /// [`BlobReader`] instead.
    fn get(&self, sha256: &str) -> Result<PathBuf, BlobError>;
    fn has(&self, sha256: &str, size: u64) -> bool;
}

/// Portable, capability-scoped reads by content digest: no paths, no
/// caller-chosen storage keys. Works the same in a browser, at the edge and
/// natively, and over `ragbaz:host/object-store`.
pub trait BlobReader {
    /// Size of a stored blob, or `None` when absent.
    fn stat(&self, sha256: &str) -> Result<Option<u64>, BlobError>;
    /// Bytes `range` of a stored blob, end clamped to its size. An empty
    /// range, or one starting at or beyond the end, is `Invalid`.
    fn read_range(&self, sha256: &str, range: Range<u64>) -> Result<Vec<u8>, BlobError>;
}

/// Decode the SHA-256-only OCI wire profile into the existing raw digest key.
/// Does not authorize a lookup or accept a path, tag, or other algorithm.
pub fn oci_sha256(digest: &str) -> Result<&str, BlobError> {
    let raw = digest.strip_prefix("sha256:").ok_or_else(||
        BlobError::Invalid("expected OCI sha256 digest".into()))?;
    if !valid_digest(raw) {
        return Err(BlobError::Invalid("invalid OCI SHA-256 digest".into()));
    }
    Ok(raw)
}

/// Verify an OCI descriptor's original bytes via a caller-authorized reader.
/// The caller sets the maximum admitted size. Reads are bounded to 1 MiB;
/// short, oversized, missing or corrupted ranges fail closed. No bytes are
/// returned, and no association, signature, durability or publication is implied.
pub fn verify_oci_blob(
    reader: &dyn BlobReader, digest: &str, size: u64, max_bytes: u64,
) -> Result<(), BlobError> {
    use sha2::{Digest, Sha256};
    let raw = oci_sha256(digest)?;
    if size > max_bytes {
        return Err(BlobError::Invalid("OCI blob exceeds byte budget".into()));
    }
    if reader.stat(raw)?.ok_or(BlobError::NotFound)? != size {
        return Err(BlobError::Checksum);
    }
    let mut hash = Sha256::new();
    let mut offset = 0_u64;
    while offset < size {
        let end = offset.saturating_add(1024 * 1024).min(size);
        let bytes = reader.read_range(raw, offset..end)?;
        if bytes.len() as u64 != end - offset {
            return Err(BlobError::Checksum);
        }
        hash.update(&bytes);
        offset = end;
    }
    if format!("{:x}", hash.finalize()) != raw {
        return Err(BlobError::Checksum);
    }
    Ok(())
}

/// In-memory blobs keyed by verified SHA-256: portable (wasm included).
#[derive(Default)]
pub struct MemoryBlobs {
    blobs: std::sync::Mutex<std::collections::BTreeMap<String, Vec<u8>>>,
}

impl MemoryBlobs {
    pub fn new() -> Self {
        Self::default()
    }

    /// Store bytes under their digest; returns (sha256, size).
    pub fn put(&self, data: &[u8]) -> Result<(String, u64), BlobError> {
        use sha2::{Digest, Sha256};
        let digest = format!("{:x}", Sha256::digest(data));
        self.blobs
            .lock()
            .map_err(|_| BlobError::Io("memory blob lock poisoned".into()))?
            .entry(digest.clone())
            .or_insert_with(|| data.to_vec());
        Ok((digest, data.len() as u64))
    }
}

fn valid_digest(sha256: &str) -> bool {
    sha256.len() == 64 && sha256.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

impl BlobReader for MemoryBlobs {
    fn stat(&self, sha256: &str) -> Result<Option<u64>, BlobError> {
        if !valid_digest(sha256) {
            return Err(BlobError::Invalid("sha256 must be 64 lowercase hex characters".into()));
        }
        let blobs = self.blobs.lock().map_err(|_| BlobError::Io("memory blob lock poisoned".into()))?;
        Ok(blobs.get(sha256).map(|b| b.len() as u64))
    }

    fn read_range(&self, sha256: &str, range: Range<u64>) -> Result<Vec<u8>, BlobError> {
        let size = self.stat(sha256)?.ok_or(BlobError::NotFound)?;
        if range.start >= range.end || range.start >= size {
            return Err(BlobError::Invalid(format!("range {}..{} outside {size} bytes", range.start, range.end)));
        }
        let blobs = self.blobs.lock().map_err(|_| BlobError::Io("memory blob lock poisoned".into()))?;
        let bytes = blobs.get(sha256).ok_or(BlobError::NotFound)?;
        Ok(bytes[range.start as usize..range.end.min(size) as usize].to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_oci_descriptor_bytes_and_boundaries() {
        let blobs = MemoryBlobs::new();
        let data = vec![42; 1024 * 1024 + 17];
        let (raw, size) = blobs.put(&data).unwrap();
        let digest = format!("sha256:{raw}");
        assert_eq!(oci_sha256(&digest).unwrap(), raw);
        verify_oci_blob(&blobs, &digest, size, size).unwrap();
        assert!(verify_oci_blob(&blobs, &digest, size, size - 1).is_err());
        assert!(verify_oci_blob(&blobs, &digest, size - 1, size).is_err());
        assert!(oci_sha256(&raw).is_err());
        assert!(oci_sha256("sha256:../x").is_err());
        let (empty, _) = blobs.put(b"").unwrap();
        verify_oci_blob(&blobs, &format!("sha256:{empty}"), 0, 0).unwrap();
        // A malicious host can supply a correctly sized but corrupt byte range.
        struct Wrong;
        impl BlobReader for Wrong {
            fn stat(&self, _: &str) -> Result<Option<u64>, BlobError> { Ok(Some(1)) }
            fn read_range(&self, _: &str, _: Range<u64>) -> Result<Vec<u8>, BlobError> {
                Ok(vec![0])
            }
        }
        let (one, _) = blobs.put(b"x").unwrap();
        assert!(matches!(verify_oci_blob(&Wrong, &format!("sha256:{one}"), 1, 1),
            Err(BlobError::Checksum)));
    }

    #[test]
    fn memory_blobs_read_by_digest_and_range() {
        let blobs = MemoryBlobs::new();
        let (digest, size) = blobs.put(b"hello world").unwrap();
        assert_eq!(digest, "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9");
        assert_eq!(blobs.stat(&digest).unwrap(), Some(size));
        assert_eq!(blobs.read_range(&digest, 6..100).unwrap(), b"world");
        assert!(matches!(blobs.read_range(&digest, 11..12), Err(BlobError::Invalid(_))));
        assert!(matches!(blobs.read_range(&digest, 3..3), Err(BlobError::Invalid(_))));
        assert!(matches!(blobs.stat("../etc/passwd"), Err(BlobError::Invalid(_))));
        assert_eq!(blobs.stat(&"0".repeat(64)).unwrap(), None);
    }
}
