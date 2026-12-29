use std::path::Path;
use vault_kit::VaultExportManifest;
use super::VaultStatusSnapshot;

/// `moot_vault_status` — report whether the vault carries a manifest and,
/// if so, its header. Pure filesystem read through VaultKit's codec; mutates
/// nothing. The note count is the manifest's entry count.
/// Used by the selected-v2 status provider.
pub fn vault_status_snapshot(vault_path: &Path) -> Result<VaultStatusSnapshot, String> {
    let manifest = VaultExportManifest::read(vault_path).map_err(|e| e.to_string())?;
    Ok(match manifest {
        None => VaultStatusSnapshot {
            manifest_present: false,
            path: vault_path.display().to_string(),
            last_export: None,
            note_count: None,
        },
        Some(manifest) => VaultStatusSnapshot {
            manifest_present: true,
            path: vault_path.display().to_string(),
            last_export: Some(manifest.exported_at),
            note_count: Some(u64::try_from(manifest.files.len()).map_err(|_| "vault_status: note count overflow".to_owned())?),
        },
    })
}
