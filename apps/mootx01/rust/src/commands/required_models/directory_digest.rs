//! commands/required_models/directory_digest.rs — the mootx01-directory-sha256-v1 digest of a directory, with its
//! framing tag.

use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

/// The framing tag of the directory digest, as in manifest_tools.py
/// `DIRECTORY_HASH_DOMAIN`.
const DIRECTORY_DIGEST_DOMAIN: &[u8] = b"mootx01-directory-sha256-v1\0";

/// The mootx01-directory-sha256-v1 digest of `directory`, the twin of
/// manifest_tools.py `directory_sha256`: the domain tag, then for each regular
/// file in order of its POSIX relative path's bytes (the same order as
/// Python's code-point sort), u64 big-endian path length, the path, u64
/// big-endian size, the bytes. A symlink anywhere is refused, so the digest
/// never depends on a target outside the directory; a directory with no file
/// is refused.
pub fn directory_digest(directory: &Path) -> Result<String, String> {
    fn walk(path: &Path, relative: &str, files: &mut Vec<(String, PathBuf)>) -> Result<(), String> {
        let meta = std::fs::symlink_metadata(path).map_err(|e| format!("{} could not be read: {e}", path.display()))?;
        let kind = meta.file_type();
        if kind.is_symlink() {
            return Err(format!("a symlink is not allowed in a directory package: {relative}"));
        }
        if kind.is_dir() {
            let entries = std::fs::read_dir(path).map_err(|e| format!("{} could not be listed: {e}", path.display()))?;
            for entry in entries {
                let entry = entry.map_err(|e| format!("{} could not be listed: {e}", path.display()))?;
                let name = entry.file_name().to_str()
                    .ok_or_else(|| format!("a file name under {} is not UTF-8", path.display()))?.to_string();
                let child = if relative.is_empty() { name.clone() } else { format!("{relative}/{name}") };
                walk(&entry.path(), &child, files)?;
            }
        } else if kind.is_file() {
            files.push((relative.to_string(), path.to_path_buf()));
        }
        Ok(())
    }
    let mut files = Vec::new();
    walk(directory, "", &mut files)?;
    if files.is_empty() {
        return Err(format!("the directory package holds no file: {}", directory.display()));
    }
    files.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let mut hasher = Sha256::new();
    hasher.update(DIRECTORY_DIGEST_DOMAIN);
    for (relative, path) in files {
        let mut file = std::fs::File::open(&path).map_err(|e| format!("{relative} could not be opened: {e}"))?;
        let size = file.metadata().map_err(|e| format!("{relative} could not be read: {e}"))?.len();
        hasher.update((relative.len() as u64).to_be_bytes());
        hasher.update(relative.as_bytes());
        hasher.update(size.to_be_bytes());
        let copied = std::io::copy(&mut file, &mut hasher).map_err(|e| format!("{relative} could not be read: {e}"))?;
        // A file that changed size while it was read would frame a length its
        // bytes do not match.
        if copied != size { return Err(format!("{relative} changed while it was read")); }
    }
    Ok(format!("{:x}", hasher.finalize()))
}
