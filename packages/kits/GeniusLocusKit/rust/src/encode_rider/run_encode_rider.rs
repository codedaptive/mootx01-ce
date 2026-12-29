//! `run_encode_rider`: the room rollup, fingerprint lane write, centroid fold and
//! encode-completion marker for one drain unit.

use super::CentroidFold;

/// Run the encode rider for one drain unit. `corpus` is `None` once the engine is gone,
/// and the room rollup is skipped; `vector_store` `None` leaves the fingerprint lane dark.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_encode_rider(
    estate: &locus_kit::estate::Estate,
    corpus: Option<&corpus_kit::CorpusContentEngine>,
    room_rollup_watch: &crate::coordinator::RoomRollupWatch,
    vector_store: Option<&std::sync::Arc<synapsekit::VectorStore>>,
    centroid_fold: Option<&CentroidFold>,
    drawer_ids: &[String],
    unit_session_id: &str,
    encode_completed_at_ms: i64,
) {
    if let Some(corpus) = corpus {
        crate::coordinator::rollup_rooms_coalesced(estate, drawer_ids, corpus, room_rollup_watch);
    }

    // (2) Structural fingerprint lane: one `distillation-features-v1`
    // entry per encoded drawer, so the drawer is reachable by the
    // fingerprint recall lane and by consolidation's cluster
    // detection from the moment it is searchable in the corpus.
    // Stamped with the encode-end instant the callback delivers,
    // the same instant the marker below carries.
    let mut lane_drawers = Vec::with_capacity(drawer_ids.len());
    for drawer_id in drawer_ids {
        match estate.drawer_by_id(drawer_id) {
            Ok(Some(d)) if !d.content.is_empty() => lane_drawers.push(d),
            _ => {}
        }
    }
    // One vector-store write for the whole drain unit.
    let lane_inputs: Vec<(&str, &str)> =
        lane_drawers.iter().map(|d| (d.id.as_str(), d.content.as_str())).collect();
    if let Err(error) = crate::brain::fingerprint_lane::write_structural_fingerprints(
        vector_store,
        &lane_inputs,
        encode_completed_at_ms,
    ) {
        eprintln!("[glk] fingerprint lane write failed after encode: {error:?}");
    }

    if let Some(fold) = centroid_fold {
        if let Err(error) = fold(drawer_ids, encode_completed_at_ms) {
            eprintln!("[glk] centroid fold after encode failed: {error}");
        }
    }

    // (3) Encode-completion audit marker: exactly one
    // per drain unit, anchored on the unit's first drawer,
    // carrying the queue session id and row count in the
    // reason column. Flag-gated ON by default
    // (MOOTX01_ENCODE_MARKERS=off disables); "markers
    // present" is a provenance input to the artifact
    // build (B2). Best-effort like the rollup: a marker
    // failure must never fail the drain.
    if crate::coordinator::encode_markers_enabled() {
        if let Some(first_id) = drawer_ids.first() {
            // Best-effort, but a swallowed failure is still
            // LOGGED: silent forever-failure would make
            // artifacts unmeasurable with no operator signal
            // (B7's hard-fail depends on markers existing).
            if let Err(e) = estate.append_encode_complete_marker(
                first_id,
                drawer_ids.len(),
                unit_session_id,
                encode_completed_at_ms,
            ) {
                eprintln!(
                    "[glk] encode-completion marker failed for unit {unit_session_id}: {e:?}"
                );
            }
        }
    }
}
