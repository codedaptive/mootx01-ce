use genius_locus_kit::{EstateManifestEncryption, EstateOpenPosture, EstatePostureMismatch, EstateRecord};
use persistence_kit::EstateEncryptionConfig;

pub(crate) fn require_config_posture(
    record: &EstateRecord,
    encryption_config: &EstateEncryptionConfig,
) -> Result<bool, String> {
    let requested = EstateManifestEncryption::for_config(encryption_config);
    let refusal = |mismatch: EstatePostureMismatch| {
        let database_path = record.database_path();
        let path_text = database_path.to_string_lossy();
        format!("aria-mcp: cannot open SQLite estate at {path_text:?}: {mismatch}")
    };
    EstateOpenPosture::require_requested_posture(record, requested).map_err(refusal)?;
    let declaration = EstateOpenPosture::manifest_encryption_of(record).ok().flatten();
    EstateOpenPosture::refresh_encryption(record, requested, declaration)
        .map(|posture| posture.is_none())
        .map_err(refusal)
}
