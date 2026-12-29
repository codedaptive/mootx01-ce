//! The digest of a template directory.
use super::template_file_digests;
use sha2::{Digest, Sha256};
use std::path::Path;

/// Digest binds exact template file bytes and names to the selector head schema:
/// the SHA-256 of the sorted `name\tsha256\n` lines of `template_file_digests`
/// (`filename-tab-sha256-newline-v1`).
pub fn template_directory_digest(directory: &Path) -> Result<String, String> {
    let identities = template_file_digests(directory)?;
    if identities.is_empty() {
        return Err("template directory has no JSON definitions".into());
    }
    let identity: String = identities
        .into_iter()
        .map(|(name, hash)| format!("{name}\t{hash}\n"))
        .collect();
    Ok(format!("{:x}", Sha256::digest(identity.as_bytes())))
}
