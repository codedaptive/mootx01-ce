//! commands/dream/refresh_manifest_after_open.rs — `refresh_manifest_after_open`, the dream runner's after-open step.

use genius_locus_kit::{EstateManifestEncryption, EstateRecord};

pub(super) fn refresh_manifest_after_open(
    record: &EstateRecord,
    encryption: EstateManifestEncryption,
    declaration: Option<EstateManifestEncryption>,
    now_secs: f64,
) -> Result<(), String> {
    let now_millis = substrate_types::epoch_millis::epoch_millis_from_secs(now_secs);
    let refreshed = genius_locus_kit_migrations::refresh_current_manifest(record, None, encryption, declaration, now_millis)
        .map_err(|e| e.to_string())?;
    if refreshed == genius_locus_kit_migrations::ManifestRefreshOutcome::Written {
        eprintln!(
            "mootx01 dream: estate manifest refreshed (format {}, schema {})",
            genius_locus_kit::estate_format::EstateFormatVersion::CURRENT,
            genius_locus_kit_migrations::composite_schema_version()
        );
    }
    Ok(())
}
