use genius_locus_kit::{EstateManifestEncryption, EstateRecord};
use genius_locus_kit_migrations::{ManifestRefreshError, ManifestRefreshOutcome};

pub(super) fn record_encrypted_after_migration(
    record: &EstateRecord,
    now_millis: i64,
    write: impl FnOnce(
        &EstateRecord,
        EstateManifestEncryption,
        Option<EstateManifestEncryption>,
        i64,
    ) -> Result<ManifestRefreshOutcome, ManifestRefreshError>,
) -> Result<(), String> {
    write(record, EstateManifestEncryption::Encrypted, None, now_millis)
        .map(|_| ())
        .map_err(|e| e.to_string())
}
