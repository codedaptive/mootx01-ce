//! `EstateCoordinator::wire_corpus_on_encoded`: Install the registered Corpus's `on_encoded` encode
//! rider for `handle`: (1) room rollup, (2) the structural fingerprint lane entry for each encoded
//! drawer (`brain::fingerprint_lane`) with the container centroid fold, and (3) the
//! encode-completion audit marker.

use super::*;

impl EstateCoordinator {
    /// Install the registered Corpus's `on_encoded` encode rider for
    /// `handle`: (1) room rollup, (2) the structural fingerprint lane entry
    /// for each encoded drawer (`brain::fingerprint_lane`) with the container
    /// centroid fold, and (3) the encode-completion audit marker. The work
    /// itself is `encode_rider::run_encode_rider`. Every step is
    /// best-effort: the drawer rows and the corpus index are durable, and a
    /// failed rider step is repeated on the drawer's next encode.
    /// The rider stamps the lane, the centroid fold and the marker with the
    /// encode-end instant the callback delivers.
    ///
    /// Call AFTER `register_corpus` / `register_vector_store` and BEFORE any
    /// eager `mount_ingest_queue` that could resume a persisted encode
    /// backlog — the resumed batches must find the rider already installed
    /// or they encode without the rider's work.
    ///
    /// No-op when no Corpus or no estate is registered for the handle
    /// (LocusOnly estates run no encode drain). Idempotent: `set_on_encoded`
    /// replaces any callback already installed.
    pub fn wire_corpus_on_encoded(&self, handle: &EstateHandle) {
        let Some(corpus) = self.corpus_kits.get(handle).cloned() else {
            return;
        };
        let Some(estate) = self.registry.get(handle).cloned() else {
            return;
        };
        // Capture cheap clones (Arc-backed, Send+Sync) so the Corpus drain
        // worker's callback can write the lane without re-entering the
        // coordinator (the worker thread must never take the coordinator
        // lock — the drain can run while a tool call holds it). The callback
        // is stored ON the engine, so it holds no engine reference of its own.
        // VectorStore for the fingerprint lane; may be absent (lane dark,
        // matching the estate's semantic-tier wiring).
        let vector_store_for_callback = self.vector_stores.get(handle).cloned();
        let centroid_fold = if vector_store_for_callback.is_some() {
            match self.container_centroid_fold_callback(handle) {
                Ok(callback) => Some(callback),
                Err(error) => {
                    eprintln!("[glk] centroid callback setup failed: {error:?}");
                    None
                }
            }
        } else { None };
        let watch = Arc::new(RoomRollupWatch {
            pending: std::sync::Mutex::new(None),
            root_rebuild_owed: std::sync::atomic::AtomicBool::new(
                estate.meta(ROOM_ROLLUP_PENDING_META_KEY).ok().flatten().as_deref() == Some("1"),
            ),
            rollups_landed: std::sync::atomic::AtomicU64::new(0),
        });
        self.room_rollup_watches.borrow_mut().insert(*handle, Arc::clone(&watch));
        let weak_corpus = std::sync::Arc::downgrade(&corpus);
        corpus.set_on_encoded(move |drawer_ids, unit_session_id, encode_completed_at_ms| {
            crate::encode_rider::run_encode_rider(
                &estate,
                weak_corpus.upgrade().as_deref(),
                &watch,
                vector_store_for_callback.as_ref(),
                centroid_fold.as_ref(),
                drawer_ids,
                unit_session_id,
                encode_completed_at_ms,
            );
        });
    }
}
