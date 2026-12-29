//! The integration tests' route to the crate-private encode rider, so a test can
//! drive it with a recording fold and its own session id. Compiled only with the
//! `test-seams` feature.

/// Run the encode rider for one drain unit; see `crate::encode_rider::run_encode_rider`.
#[allow(clippy::too_many_arguments)]
pub fn run_encode_rider_seam(
    estate: &locus_kit::estate::Estate,
    corpus: Option<&corpus_kit::CorpusContentEngine>,
    pending_rollups: &std::sync::Mutex<Option<std::collections::HashMap<uuid::Uuid, i64>>>,
    root_rebuild_owed: bool,
    vector_store: Option<&std::sync::Arc<synapsekit::VectorStore>>,
    centroid_fold: Option<&std::sync::Arc<dyn Fn(&[String], i64) -> Result<(), String> + Send + Sync>>,
    drawer_ids: &[String],
    unit_session_id: &str,
    encode_completed_at_ms: i64,
) {
    let watch = crate::coordinator::RoomRollupWatch {
        pending: std::sync::Mutex::new(pending_rollups.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).take()),
        root_rebuild_owed: std::sync::atomic::AtomicBool::new(root_rebuild_owed),
        rollups_landed: std::sync::atomic::AtomicU64::new(0),
    };
    crate::encode_rider::run_encode_rider(
        estate,
        corpus,
        &watch,
        vector_store,
        centroid_fold,
        drawer_ids,
        unit_session_id,
        encode_completed_at_ms,
    );
    *pending_rollups.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) =
        watch.pending.into_inner().unwrap_or_else(|poisoned| poisoned.into_inner());
}
