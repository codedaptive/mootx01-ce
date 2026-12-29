//! Stages the bundled minisign key for `minisign -p`.

use std::path::Path;

use super::minisign_constants::MINISIGN_PUBLIC_KEY;
use super::release_error::ReleaseError;

/// Stage the embedded minisign public key at `path` for `minisign -p`.
///
/// The file is created exclusively (it refuses a pre-existing regular file or
/// symlink without removing it) and private (mode 0600 on Unix). If the write
/// fails after the file was created, the file is removed. Open and write
/// failures return `ReleaseError::Checksum` with staging context and the
/// original native error detail.
pub(crate) fn stage_minisign_public_key(path: &Path) -> Result<(), ReleaseError> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .map_err(|e| ReleaseError::Checksum(format!("could not stage minisign public key: {e}")))?;
    if let Err(e) = std::io::Write::write_all(&mut file, MINISIGN_PUBLIC_KEY.as_bytes()) {
        drop(file);
        let _ = std::fs::remove_file(path);
        return Err(ReleaseError::Checksum(format!(
            "could not stage minisign public key: {e}"
        )));
    }
    Ok(())
}

#[cfg(test)]
#[path = "stage_minisign_public_key_tests.rs"]
mod tests;
