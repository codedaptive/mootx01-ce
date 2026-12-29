use std::collections::BTreeMap;
use std::path::Path;
use crate::sha256_hex::sha256_hex;

/// Enumerate every `.md` note file under `vault_path` (skipping hidden files
/// and directories), hash each one's raw bytes with SHA-256, and return a
/// BTreeMap from forward-slash vault-relative path to lowercase hex digest.
/// Export stamps (`vault_export_stamps`) hash the same raw bytes, so reconcile
/// compares like with like.
///
/// The filter matches `ObsidianAdapter::to_ir`:
/// - Skips hidden files/dirs so `.moot/export-manifest.json` is never stamped
///   into its own manifest.
/// - Skips OKF navigation files (`index.md`, `log.md`) that `from_ir` emits
///   for progressive-disclosure nav but that `to_ir` never imports as notes.
///   Without this skip the manifest count is inflated by one per folder.
pub fn hash_all_notes(
    vault_path: &Path,
) -> Result<BTreeMap<String, String>, std::io::Error> {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    collect_and_hash(vault_path, vault_path, &mut out)?;
    Ok(out)
}

fn collect_and_hash(
    dir: &Path,
    vault_root: &Path,
    out: &mut BTreeMap<String, String>,
) -> Result<(), std::io::Error> {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        // Skip hidden files and directories.
        if name_str.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            collect_and_hash(&path, vault_root, out)?;
        } else if file_type.is_file() && name_str.ends_with(".md") {
            // Skip OKF navigation files: ObsidianAdapter::to_ir skips the stems
            // "index" and "log" on read. Without this skip the manifest count is
            // inflated by one per folder (one index.md is emitted per folder by
            // from_ir), breaking noteCount assertions and drift detection.
            let stem = name_str.trim_end_matches(".md");
            if stem == "index" || stem == "log" {
                continue;
            }
            // Vault-relative path with forward slashes.
            let rel = path
                .strip_prefix(vault_root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            out.insert(rel, sha256_hex(&std::fs::read(&path)?));
        }
    }
    Ok(())
}
