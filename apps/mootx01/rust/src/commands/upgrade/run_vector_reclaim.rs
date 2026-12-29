use super::*;

/// Reclaim the vector rows nothing serves at schema 20 (ENCODER_RERANK
/// CONTRACT §12): every row of the retired dense families and every row at a
/// non-serving generation, then a VACUUM when anything was deleted. The estate
/// is opened through the registry's maintenance path first, for the same
/// ledger-id ordering as the span-encode step: `new_sqlite_for_maintenance_with_report_at`
/// runs at `now_ms` and its registry is dropped, then a `SqliteDrawerStore` is opened over the same
/// file and its storage goes to `reclaim_vector_rows`. Idempotent: a reclaimed
/// estate deletes nothing and skips the VACUUM.
///
/// `mootx01 upgrade` is the ONLY migration vehicle.
/// Returns successful no-work or completion. A failed reclaim or missing
/// daemon-quiesce result is a failure, not successful no-work.
/// The drawer store takes the command's epoch-millisecond `now_ms`.
pub(super) fn run_vector_reclaim(record: &EstateRecord, now_ms: i64) -> StepResult {
    use locus_kit::drawer_store::DrawerStore;
    use locus_kit::drawer_store_sqlite::SqliteDrawerStore;

    let estate = record.database_path();
    if !estate.exists() {
        return Ok(());
    }
    let Some(ok) = with_resident_daemon_quiesced(
        &record.pid_path(),
        "vector reclaim",
        &PlatformDaemon,
        || {
            let result = (|| -> Result<(usize, usize, i64), StepCause> {
                let reg = maintenance_registry(&estate.display().to_string(), now_ms)?;
                drop(reg);
                let store = SqliteDrawerStore::from_path(&estate.display().to_string(), now_ms, None, 5.0)
                    .map_err(StepCause::owner_display)?;
                let storage = store.storage().ok_or_else(|| StepCause::refused("drawer store exposes no storage"))?;
                reclaim_vector_rows(storage, &RETIRED_DENSE_FAMILY_MODEL_IDS)
            })();
            match result {
                Ok((0, 0, _)) => {
                    println!("  ✓ vector reclaim: nothing to reclaim");
                    Ok(())
                }
                Ok((retired, non_serving, bytes)) => {
                    println!("  ✓ vector reclaim: {retired} retired-family row(s), {non_serving} non-serving row(s) deleted; {bytes} bytes returned to filesystem");
                    Ok(())
                }
                Err(e) => {
                    println!("  ✗ vector reclaim failed: {e}\n    Every serving row is untouched. Run `mootx01 upgrade` to retry.");
                    Err(e)
                }
            }
        },
    ) else {
        return Err(StepCause::Refused(StepRefusal::Quiesce));
    };
    ok
}
