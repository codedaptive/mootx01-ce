use fact_extraction_kit::FactExtractionError;
use sha2::{Digest, Sha256};
use std::path::Path;

pub(super) fn invalid(reason: &str) -> FactExtractionError {
    FactExtractionError::InvalidRequest(reason.into())
}

pub(super) fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// A file's SHA-256, read as a stream: a judge package holds model files of a
/// gigabyte, which are never loaded whole just to be hashed.
pub(super) fn sha256_file(path: &Path) -> Result<String, FactExtractionError> {
    let mut file = std::fs::File::open(path).map_err(|_| invalid("judge package file is unreadable"))?;
    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut hasher).map_err(|_| invalid("judge package file is unreadable"))?;
    Ok(format!("{:x}", hasher.finalize()))
}
