use super::*;

/// Span encode (ENCODER_RERANK_CONTRACT §10, §12): encode spans for every
/// drawer whose bit 27 is clear under the ACTIVE registry row, so a freshly
/// upgraded estate reranks from its first query instead of waiting for the
/// REM-ALPHA duty. The estate is opened through the registry's maintenance
/// path first, which runs the migration chain (it moves the vector tier's
/// ledger rows to their SynapseKit ids before any store opens under the new
/// id) and wires the corpus; the batch work then runs through
/// `span_encode_backfill::run`. No active model, or a model whose directory or vocab
/// check fails, is a clean skip: recall stays lexical-only and the next
/// upgrade retries.
///
/// `mootx01 upgrade` is the ONLY migration vehicle.
/// Upgrade never creates content: spans are derived rows, not drawers.
/// Returns successful completion or no-work; model-unavailable reports remain nonfatal.
/// Store activation and encoding share the command's epoch-millisecond `now_ms`.
pub(super) fn run_span_encode_backfill(record: &EstateRecord, now_ms: i64) -> StepResult {
    use super::super::span_encode_backfill::{self, SpanEncodeReport};
    use locus_kit::drawer_store::DrawerStore;
    use locus_kit::drawer_store_sqlite::SqliteDrawerStore;

    let estate = record.database_path();
    if !estate.exists() {
        return Ok(());
    }
    let Some(ok) = with_resident_daemon_quiesced(
        &record.pid_path(),
        "span encode",
        &PlatformDaemon,
        || {
            let result = (|| -> Result<SpanEncodeReport, StepCause> {
                // Maintenance open: runs the migration chain and wires the
                // corpus without seeding content (upgrade never creates content).
                let reg = maintenance_registry(&estate.display().to_string(), now_ms)?;
                drop(reg);
                let store = SqliteDrawerStore::from_path(&estate.display().to_string(), now_ms, None, 5.0)
                    .map_err(StepCause::owner_display)?;
                // Migration writes the activation key: a CE 1.0.x estate arrives
                // at 20 with no `embedding_provider`, and only `provision` and
                // this upgrade step ever write it.
                // The next serve open reads it and activates the encoder.
                let key = genius_locus_kit::EstateCoordinator::EMBEDDING_PROVIDER_META_KEY;
                let absent = store
                    .get_meta(key)
                    .map_err(StepCause::owner_display)?
                    .map(|v| v.is_empty())
                    .unwrap_or(true);
                if absent {
                    store
                        .set_meta(key, genius_locus_kit::EstateCoordinator::ENCODER_PROVIDER_ID)
                        .map_err(StepCause::owner_display)?;
                    println!("  ✓ encoder: span encoder is now the default recall stage (embedding_provider = encoder)");
                }
                let storage = store.storage().ok_or_else(|| StepCause::refused("drawer store exposes no storage"))?;
                span_encode_backfill::run(storage, &store, &EstateCatalog::configuration_directory(), now_ms,
                    aria_mcp::runtime::encoder_compute_units_for(record).bulk)
            })();
            match result {
                Ok(SpanEncodeReport::NoActiveModel) => {
                    println!("  ✓ span encode: no active encoder model registered; recall stays lexical-only");
                    Ok(())
                }
                Ok(SpanEncodeReport::ModelUnavailable(reason)) => {
                    println!("  ✓ span encode: encoder unavailable ({reason}); recall stays lexical-only until the model ships");
                    Ok(())
                }
                Ok(SpanEncodeReport::Encoded { drawers: 0, remaining: 0, .. }) => {
                    println!("  ✓ span encode: every drawer is indexed under the active model");
                    Ok(())
                }
                Ok(SpanEncodeReport::Encoded { drawers, spans, remaining }) => {
                    println!("  ✓ span encode: {drawers} drawer(s), {spans} span(s) written; {remaining} drawer(s) still owed");
                    Ok(())
                }
                Err(e) => {
                    println!(
                        "  ✗ span encode failed: {e}\n    Recall keeps serving lexical-only; the duty encodes the remaining drawers. Run `mootx01 upgrade` to retry."
                    );
                    Err(e)
                }
            }
        },
    ) else {
        return Err(StepCause::Refused(StepRefusal::Quiesce));
    };
    ok
}
