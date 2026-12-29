use super::*;

/// Vacuum the whole-record float rows (`vectors` kind 1) and the `hnsw_graph`
/// rows nothing serves any more (GENIUSLOCUSKIT_SPEC I-26). The 1.6 → 1.7
/// and 1.7 → 1.8 capsules do the work inside the registry's migration chain
/// when the estate opens (the 1.6 → 1.7 capsule also rebuilds the binary
/// sidecar and releases the float representation claim; the 1.7 → 1.8 capsule
/// seeds fact_extraction), so this step counts the rows before the open,
/// opens the estate through the registry's maintenance path, counts again, and
/// returns the freed pages to the filesystem with a VACUUM when anything was
/// deleted. It runs BEFORE the shared-content reclaim and before the ssc facts
/// backfill: the first estate open of the sequence, so the migration chain runs
/// here and leaves the estate reclaim-pending; the shared-content reclaim step
/// that follows collects that state. Every later step finds the estate at 1.8. Idempotent: a
/// vacuumed estate deletes nothing and skips the VACUUM.
///
/// `mootx01 upgrade` is the ONLY migration vehicle.
/// Returns successful completion or no-work, otherwise the failure as a
/// `StepCause`: an owner's cause as returned, or a CLI refusal (the quiesce among them).
/// All drawer-store opens use the command's epoch-millisecond `now_ms`.
pub(super) fn run_whole_record_vacuum(record: &EstateRecord, now_ms: i64) -> StepResult {
    use locus_kit::drawer_store::DrawerStore;
    use locus_kit::drawer_store_sqlite::SqliteDrawerStore;

    let estate = record.database_path();
    if !estate.exists() {
        return Ok(());
    }
    let Some(ok) = with_resident_daemon_quiesced(
        &record.pid_path(),
        "whole-record vacuum",
        &PlatformDaemon,
        || {
            let path = estate.display().to_string();
            let result = (|| -> Result<(usize, usize, i64), StepCause> {
                let before = whole_record_row_counts(&path, now_ms)?;
                // The maintenance open runs the migration chain, which runs the
                // 1.6 → 1.7 and 1.7 → 1.8 capsules on an estate that has not
                // taken them yet. Dropping the registry stops and joins the drain worker.
                let reg = maintenance_registry(&path, now_ms)?;
                drop(reg);
                let after = whole_record_row_counts(&path, now_ms)?;
                let float_rows = before.0.saturating_sub(after.0);
                let graph_rows = before.1.saturating_sub(after.1);
                let mut reclaimed_bytes = 0i64;
                if float_rows + graph_rows > 0 {
                    let store = SqliteDrawerStore::from_path(&path, now_ms, None, 5.0)
                        .map_err(StepCause::owner_display)?;
                    let storage = store.storage().ok_or_else(|| StepCause::refused("drawer store exposes no storage"))?;
                    reclaimed_bytes = storage
                        .perform_maintenance(None, None)
                        .map_err(StepCause::owner_debug)?
                        .reclaimed_bytes;
                }
                Ok((float_rows, graph_rows, reclaimed_bytes))
            })();
            match result {
                Ok((0, 0, _)) => {
                    println!("  ✓ whole-record vacuum: nothing to reclaim");
                    Ok(())
                }
                Ok((float_rows, graph_rows, bytes)) => {
                    println!("  ✓ whole-record vacuum: {float_rows} float row(s), {graph_rows} graph row(s) deleted; {bytes} bytes returned to filesystem");
                    Ok(())
                }
                Err(e) => {
                    println!("  ✗ whole-record vacuum failed: {e}\n    Every serving row is untouched. Run `mootx01 upgrade` to retry.");
                    Err(e)
                }
            }
        },
    ) else {
        return Err(StepCause::Refused(StepRefusal::Quiesce));
    };
    ok
}
