//! The per-note stamps `moot_vault_export` hands to VaultKit's manifest merge
//! (`VaultExportManifest::merge`).

use std::collections::BTreeMap;
use std::path::{Component, Path};
use vault_kit::{VaultExportManifestEntry, VaultKitError};

/// SHA-256 the export-written notes and return their manifest stamps, keyed by
/// vault-relative path.
///
/// `written_paths` is the export's receipt (`ExportReport::note_paths`): the
/// only notes whose disk content is known to agree with the estate's record at
/// this instant. Hashing is restricted to that set: stamping a note the export
/// did not write (foreign, scope-excluded, or user-edited and not re-exported)
/// would certify agreement nobody verified, and a note so mis-certified matches
/// the manifest on the next reconcile and is never surfaced again. Un-stamped
/// notes fall into reconcile's "added" bucket: changed / needs review.
///
/// Every path is checked for containment before any file is read. The hash is
/// over the file's raw bytes, the same hash `vault_tools::hash_all_notes`
/// takes, so reconcile compares like with like; a text round trip can change
/// the bytes (a UTF-8 BOM, for one) and would report an untouched note as
/// modified. The stamps carry no drawer id: this layer knows the path the
/// export wrote, not which drawer it came from (S-575 item 5).
pub fn export_stamps(
    vault_path: &Path,
    written_paths: &[String],
) -> Result<BTreeMap<String, VaultExportManifestEntry>, VaultKitError> {
    if written_paths.iter().any(|rel| escapes_vault_root(rel)) {
        return Err(VaultKitError::AdapterError(
            "manifest stamp path escapes the vault root; stamp refused".to_owned(),
        ));
    }
    let mut stamps = BTreeMap::new();
    for rel in written_paths {
        let path = vault_path.join(rel);
        // Regular-file gate: `std::fs::read` follows symlinks, so a note
        // swapped for a symlink between the export's write and this hash would
        // stamp the hash of any file this process can read. `symlink_metadata`
        // does not follow links, so it sees live and broken symlinks alike. A
        // symlink, directory or missing path is skipped, not stamped, so it
        // surfaces as changed / needs review on the next reconcile.
        if !std::fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_file()) {
            continue;
        }
        let bytes = std::fs::read(&path).map_err(|error| VaultKitError::AdapterError(error.to_string()))?;
        stamps.insert(rel.clone(), VaultExportManifestEntry::new(crate::sha256_hex::sha256_hex(&bytes), None));
    }
    Ok(stamps)
}

/// The export's writer refuses traversal before a path reaches the stamp, but
/// that is containment by call ordering. Checking here too keeps a caller with
/// un-vetted paths from turning the stamp read into an arbitrary-file hash
/// oracle. On every platform this refuses everything that writer refuses
/// lexically (any non-normal path component), plus interior "." and empty
/// components, which the writer normalizes away (it accepts `a/./b.md` and
/// `a//b.md`). Refused: a leading '/', a backslash, an empty, "." or ".."
/// component split on '/', and any component `Path::components` reads as a
/// root or a prefix. That last check is what refuses a drive prefix on Windows
/// (`C:/x.md`, `C:x.md`), which would make `join` replace the vault path; on
/// unix `C:` is an ordinary name and stays accepted, as the writer accepts it.
fn escapes_vault_root(rel: &str) -> bool {
    rel.starts_with('/')
        || rel.contains('\\')
        || rel.split('/').any(|component| component.is_empty() || component == "." || component == "..")
        || Path::new(rel).components().any(|component| matches!(component, Component::Prefix(_) | Component::RootDir))
}
