//! The streamed SHA-256 of a file.

use std::path::Path;

use sha2::{Digest, Sha256};

use super::release_error::ReleaseError;

/// The SHA-256 of the file at `path` as lowercase hex, read as a stream in
/// 1 MiB chunks, so a model tarball of a gigabyte is never loaded whole. Shared
/// by the release upgrade and `mootx01 models install`.
pub fn sha256_hex(path: &Path) -> Result<String, ReleaseError> {
    use std::io::Read;
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 20];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 { break; }
        hasher.update(&buffer[..n]);
    }
    let digest = hasher.finalize();
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
#[path = "sha256_hex_tests.rs"]
mod tests;
