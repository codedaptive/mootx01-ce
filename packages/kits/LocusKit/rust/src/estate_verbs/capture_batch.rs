use crate::drawer::Drawer;
use crate::drawer_store::{subject_length, SUBJECT_LENGTH_CONTRACT};
use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::frames::CaptureFrame;
use crate::telemetry::epoch_ms_to_secs;
use intellectus_lib::{report, EventKind, StatSample};

impl Estate {
    // -----------------------------------------------------------------------
    // capture_batch
    // -----------------------------------------------------------------------

    /// Capture a batch of drawers without triggering per-drawer Merkle rollup.
    ///
    /// Intended for bulk-import paths (e.g. `moot_palace_import`) where calling
    /// `rollup_merkle_roots` after every drawer write produces O(N²) recomputation
    /// work. Callers MUST call `rollup_all_merkle_roots(now)` — or trigger
    /// `reindex_missing` (which calls it) — after the batch.
    ///
    /// Each frame passes the same validation guards as the single-drawer `capture` verb,
    /// all before any write. Every drawer is then written in ONE source transaction, in
    /// input order (`DrawerStore::insert_capture_batch_with_metadata`). Inside
    /// that transaction implicit selection reads a live head (state < 3: active,
    /// pending or contested), including earlier batch writes, and skips accepted.
    /// Pending refuses through the state gate. Named predecessors override
    /// selection, also admit accepted, and inherit lineage or require a match.
    /// The full cascade shares the transaction, so the second frame of a new
    /// lineage supersedes the first, and audit and
    /// HLC order equal input order. One failing drawer rolls the whole batch back (no drawer,
    /// flip, tunnel or audit event); wing and room nodes created on demand before the
    /// transaction stay. Returns the drawers in input order. Emits one Capture event per
    /// returned drawer, in input order, after the store returns Ok, with ts equal to
    /// `now` in epoch seconds; none when the batch is refused or rolled back.
    ///
    /// # Arguments
    /// * `frames` - Capture frames to store.
    /// * `now` - Epoch-millisecond wall-clock passed to store write operations.
    pub fn capture_batch(
        &self,
        frames: Vec<CaptureFrame>,
        now: i64,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        if frames.is_empty() {
            return Ok(Vec::new());
        }
        // Validate every frame before any write: an invalid frame anywhere in
        // the batch writes nothing (no node, no drawer).
        for frame in &frames {
            // Validate all required fields (same contract as capture).
            if frame.content.is_empty() {
                return Err(LocusKitError::InvalidContent(
                    "content must not be empty".to_string(),
                ));
            }
            if frame.room.is_empty() {
                return Err(LocusKitError::InvalidContent(
                    "room must not be empty".to_string(),
                ));
            }
            if frame.lattice_anchor.udc_code.is_empty() {
                return Err(LocusKitError::InvalidContent(
                    "latticeAnchor.udcCode must not be empty (spec I-5)".to_string(),
                ));
            }
            if frame.added_by.is_empty() {
                return Err(LocusKitError::InvalidContent(
                    "addedBy must not be empty".to_string(),
                ));
            }
            if frame.embedding_model_id.is_empty() {
                return Err(LocusKitError::InvalidContent(
                    "embeddingModelID must not be empty".to_string(),
                ));
            }
            // Same subject contract as capture() (SPEC B-18): 1–120 grapheme
            // clusters when present; None files as subject debt (B-21).
            if let Some(subject) = &frame.subject {
                let n = subject_length(subject);
                if n == 0 || n > SUBJECT_LENGTH_CONTRACT {
                    return Err(LocusKitError::InvalidContent(format!(
                        "subject must be 1–{SUBJECT_LENGTH_CONTRACT} characters (got {n}); \
                         omit it entirely to file as subject debt"
                    )));
                }
            }
        }

        let node_store = self.node_store.as_ref().ok_or_else(|| {
            LocusKitError::DatabaseUnavailable(
                "capture_batch: NodeStore not available — estate not fully initialized".to_string(),
            )
        })?;
        let root = node_store.root_node()?.ok_or_else(|| {
            LocusKitError::DatabaseUnavailable(
                "capture_batch: estate root node not found — estate not provisioned".to_string(),
            )
        })?;

        // `capture_batch_rows` writes the drawers in ONE source transaction
        // (`insert_capture_batch`, B-1a), so the derived-signal observer sees
        // the whole batch in one session (one wing-lexicon fold per wing, not
        // one per drawer) and finishes it before that transaction commits.
        // Only after that Ok return does this function emit one Capture event
        // per drawer, in input order, so a refused or rolled-back batch emits none.
        let drawers = self.capture_batch_rows(frames, now, node_store, &root)?;
        let estate_tag = self.estate_uuid().to_string();
        for drawer in &drawers {
            report!(StatSample::event(
                EventKind::Capture,
                0i64,
                drawer.id.clone(),
                estate_tag.clone(),
                epoch_ms_to_secs(now),
            ));
        }
        Ok(drawers)
    }
}
