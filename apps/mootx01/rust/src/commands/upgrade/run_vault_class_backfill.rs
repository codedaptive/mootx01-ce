use super::*;

/// Mark the drawers vault import captured before it marked them: the
/// vault-class bit (LocusKit operational bit 30) that keeps their text away
/// from the cloud Jev judge, through vault-kit's
/// `vault_class_marker::backfill`, which writes bit 30 and no other bit (bit 18,
/// the reserved locked zone, is untouched by every upgrade step). The drawers
/// it marks are those LocusKit's vault-import rule matches. One transaction; a
/// second run changes nothing. The estate is opened only once its resident
/// server is quiesced.
/// PostgreSQL is skipped and the step prints that: new vault imports there are
/// marked as they are written.
///
/// Returns success on completion, an absent estate, or the PostgreSQL skip.
pub(super) fn run_vault_class_backfill(record: &EstateRecord) -> StepResult {
    if record.backend != genius_locus_kit::EstateBackend::Sqlite {
        println!("  · vault-class backfill: skipped on PostgreSQL (forward-only; new vault imports are marked)");
        return Ok(());
    }
    if !record.database_path().exists() { return Ok(()); }
    with_resident_daemon_quiesced(&record.pid_path(), "vault-class backfill", &PlatformDaemon, || {
        match preference_storage(record)? {
            Some(storage) => vault_class_backfill_in(storage.as_ref()).map_err(StepCause::owner_debug),
            None => Ok(()),
        }
    }).unwrap_or(Err(StepCause::Refused(StepRefusal::Quiesce)))
}
