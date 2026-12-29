use genius_locus_kit::{EstateCatalog, EstateManifestEncryption, EstateRecord};
use genius_locus_kit_migrations as manifest_refresh;

use super::OFF_DECLARATION_LINE;

pub(super) fn record_no_encrypt_choice(active: &EstateRecord, now_millis: i64) -> Result<Vec<String>, String> {
    EstateCatalog::refuse_inside_install_tree(&active.directory).map_err(|e| format!("mootx01: {e}"))?;
    let declared = manifest_refresh::declared_encryption(active).map_err(|e| format!("mootx01: {e}"))?;
    if declared == Some(EstateManifestEncryption::Off) {
        return Ok(vec![OFF_DECLARATION_LINE.into()]);
    }
    let outcome = manifest_refresh::refresh_current_manifest(active, None, EstateManifestEncryption::Plaintext, declared, now_millis)
        .map_err(|e| format!(
            "mootx01: could not record the --no-encrypt choice in {}: {e}",
            active.manifest_path().display()
        ))?;
    if outcome == manifest_refresh::ManifestRefreshOutcome::Pending {
        return Ok(vec![
            "Estate encryption: the --no-encrypt choice was not recorded: a key is held for this estate, so its encryption is pending.".into(),
            "  Run `mootx01 upgrade` to encrypt it.".into(),
        ]);
    }
    Ok(vec![
        "Estate encryption: DISABLED (--no-encrypt). The estate will be stored unencrypted.".into(),
        "  Run `mootx01 upgrade` at any time to encrypt it.".into(),
    ])
}
