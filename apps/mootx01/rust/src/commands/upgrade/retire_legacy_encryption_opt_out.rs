use super::*;
use genius_locus_kit::{EstateBackend, EstateCatalogNames};
use persistence_kit::estate_migration::{detect_estate_file_state, EstateFileState};
use manifest_refresh::{ManifestRefreshError, ManifestRefreshOutcome};

pub(super) fn retire_legacy_encryption_opt_out(record: &EstateRecord, admission: &persistence_kit_schema_migrations::SchemaUpgradeAdmission, now_ms: i64) -> StepResult {
    let marker = record.legacy_encryption_opt_out_path();
    if !marker.exists() {
        return Ok(());
    }
    let left_in_place = |cause: StepCause| {
        println!("  ✗ legacy no-encrypt marker left in place: {cause}");
        cause
    };
    let declared = manifest_refresh::declared_encryption(record)
        .map_err(StepCause::owner_display).map_err(left_in_place)?;
    let records_off = declared == Some(EstateManifestEncryption::Off);
    // Ciphertext covers encrypted, unreadable and too-short files. Never request plaintext
    // for these files; only an encrypted declaration proves the opt-out is obsolete.
    let classified_ciphertext = !records_off && record.backend == EstateBackend::Sqlite
        && detect_estate_file_state(&record.database_path()) == EstateFileState::Ciphertext;
    if classified_ciphertext && declared != Some(EstateManifestEncryption::Encrypted) {
        println!("  · legacy no-encrypt marker left in place: the estate file is not a readable plaintext database, so no plaintext choice is recorded");
        return Ok(());
    }
    if !records_off && !classified_ciphertext {
        match manifest_refresh::refresh_current_manifest(
            record, Some(admission), EstateManifestEncryption::Plaintext, declared, now_ms,
        ) {
            Ok(ManifestRefreshOutcome::Pending) => {
                println!("  · legacy no-encrypt marker left in place: a key is held for this estate, so its encryption is pending and {} records nothing", EstateCatalogNames::MANIFEST);
                return Ok(());
            }
            Ok(ManifestRefreshOutcome::Written | ManifestRefreshOutcome::AlreadyMatched) => {}
            Err(ManifestRefreshError::PostureMismatch(m)) => return Err(refuse_posture(&m)),
            Err(e) => return Err(left_in_place(StepCause::owner_display(e))),
        }
    }
    std::fs::remove_file(&marker).map_err(StepCause::owner_display).map_err(left_in_place)?;
    if records_off {
        println!("  ✓ removed the legacy no-encrypt marker; {} records off", EstateCatalogNames::MANIFEST);
    } else if classified_ciphertext {
        println!("  ✓ removed the legacy no-encrypt marker; the estate is encrypted, so {} keeps its declaration", EstateCatalogNames::MANIFEST);
    } else {
        println!("  ✓ recorded the --no-encrypt choice in {} and removed the legacy marker", EstateCatalogNames::MANIFEST);
    }
    Ok(())
}
