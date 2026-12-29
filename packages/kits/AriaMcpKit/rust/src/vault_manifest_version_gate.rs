//! The manifest version check `moot_vault_export` and a `moot_vault_reconcile`
//! apply run before they write anything.

use vault_kit::{VaultExportManifest, VaultKitError};

/// Refuse when `manifest` has a version newer than this build's
/// `VaultExportManifest::SCHEMA_VERSION`; accept no manifest, a legacy one (no
/// version) or a known version.
///
/// `VaultExportManifest::merge` refuses a newer manifest too, but only when it
/// runs, which is after the caller's writes: the export has written its notes
/// and a reconcile apply has written to the estate by then. Callers run this
/// first, so a manifest no merge would accept stops the operation before it
/// changes the vault or the estate. The message is the text VaultKit's merge
/// refuses with, so a refusal reads the same whichever check fires.
pub fn require_mergeable_manifest(manifest: Option<&VaultExportManifest>) -> Result<(), VaultKitError> {
    match manifest.and_then(|manifest| manifest.version) {
        Some(version) if version > VaultExportManifest::SCHEMA_VERSION => Err(VaultKitError::AdapterError(format!(
            "The export manifest has version {version}, newer than {}, so it is left unchanged",
            VaultExportManifest::SCHEMA_VERSION
        ))),
        _ => Ok(()),
    }
}
