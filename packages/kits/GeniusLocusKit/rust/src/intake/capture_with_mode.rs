// intake/capture_with_mode.rs — the mode-aware capture: classify, store the row,
// then encode inline or enqueue. Over 150 lines: the verb is one method that
// cannot be cut without a logic edit.
use corpus_kit::{content_digest, ContentIndexJob, ContentIndexJobKind};
use locus_kit::drawer::Drawer;

use super::verb_fail::verb_fail;
use super::{WriteMode, UNCLASSIFIED_SENTINEL};
use crate::coordinator::{EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    // MARK: - capture (mode-aware) — D-A

    /// File a new drawer into the estate addressed by `handle`, then encode it
    /// into the estate's Corpus per `mode` (Dual-Path Intake).
    ///
    ///   • `Regular` — enqueues the drawer onto the Corpus's own ingest queue.
    ///     The Corpus drain worker ingests it and fires `on_encoded`
    ///     → room rollup. The write returns before encoding completes.
    ///   • `Impatient` — ingests the drawer into the Corpus inline before
    ///     returning, so the drawer is BM25/vector searchable immediately.
    ///
    /// Encoding is a no-op (both modes just store the drawer row) when no Corpus
    /// is registered for the estate (e.g. a LocusOnly estate).
    ///
    /// `now` is the write instant in **epoch MILLISECONDS**, explicit per the
    /// Rust determinism convention. LocusKit stores it as the drawer's `filed_at`
    /// and defaults `event_time` to it only when the frame supplies no event time.
    /// Regular mode passes it to the enqueue stamp; inline encoding uses the
    /// source record's filed date for vector filing. Neither path reads a clock
    /// for those timestamps. Callers must pass milliseconds, not seconds.
    pub fn capture_with_mode(
        &mut self,
        handle: &EstateHandle,
        frame: locus_kit::frames::CaptureFrame,
        now: i64,
        mode: WriteMode,
    ) -> Result<Drawer, VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        // One-door classification: every capture path funnels through here.
        // When the incoming frame carries the unclassified sentinel "000" AND
        // the content is non-empty, classify via
        // eidetic_lib::lookup_no_record_with_kind before filing so the drawer
        // is lattice-anchored at the moment of capture — regardless of which
        // caller (file_memory, vault import, branch promotion) reached this
        // seam. When the frame already carries an
        // explicit non-sentinel anchor (e.g. vault frontmatter `udc`),
        // preserve it — the seam does not override explicit anchors.
        //
        // The lookup is pure and deterministic over the pinned LatticeLib
        // artifacts, and panics if they did not load. An empty code
        // (UNRESOLVED content) leaves the sentinel intact — the drawer files
        // at "000" rather than failing.
        let classified_frame = if frame.lattice_anchor.udc_code == UNCLASSIFIED_SENTINEL
            && !frame.content.is_empty()
        {
            // The lookup never records, so novel tokens from user-supplied
            // memory content are NOT accumulated into the process-wide
            // SHARED_NOVEL_CACHE and do NOT flush to plaintext pool files under
            // LATTICE_POOL_DIR. Even rejected captures (empty room, unresolved
            // content) spill nothing because classification runs here, before
            // the capture write.
            let content_kind = if frame.kind == locus_kit::drawer_operational::ContentKind::Code {
                lattice_lib::FdcContentKind::Code
            } else {
                lattice_lib::FdcContentKind::Text
            };
            let anchor = eidetic_lib::lookup_no_record_with_kind(&frame.content, content_kind);
            if anchor.code.is_empty() {
                frame // UNRESOLVED: keep sentinel, still files cleanly
            } else {
                let mut f = frame;
                f.lattice_anchor = locus_kit::estate_types::LatticeAnchor {
                    udc_code: anchor.code,
                    udc_facets: f.lattice_anchor.udc_facets.clone(),
                    wikidata_qid: anchor.wikidata_qid,
                    wikidata_qids_secondary: f.lattice_anchor.wikidata_qids_secondary.clone(),
                };
                f
            }
        } else {
            frame // Explicit non-sentinel anchor: preserve as-is
        };

        // 1. Store the drawer row through the row-only capture verb, which
        //    also writes the drawer's SSC facts (contract sheet §6) before any
        //    encode reads the column.
        let drawer = self.capture(handle, classified_frame, now)?;

        // 2. Encode per mode — only when a Corpus is registered for the estate.
        if !self.has_corpus(handle) {
            // No semantic lane to feed (e.g. LocusOnly). Both modes degrade to
            // row-only — the drawer row is stored; nothing to ingest.
            return Ok(drawer);
        }

        match mode {
            WriteMode::Impatient => {
                // Ingest inline before returning. source_id = drawer.id
                // (G4); now = drawer.filed_at (capture instant) so vector filing
                // timestamps reproduce capture time. The drawer row is already
                // durably stored, so an ingest failure surfaces to the caller
                // without losing content.
                self.ingest_drawer_into_corpus(handle, &drawer)?;
                // Impatient skips the encode queue, so it also performs
                // the encode rider's work inline: the room rollup (one capture →
                // one room, O(room) once) and the structural fingerprint lane
                // entry, rather than via the Corpus drain worker's on_encoded
                // callback.
                if let Ok(estate) = self.estate_for(handle) {
                    let _ = estate.rollup_rooms_for_drawers(std::slice::from_ref(&drawer.id));
                }
                crate::brain::fingerprint_lane::write_structural_fingerprint(
                    self.vector_store_for(handle).as_ref(),
                    &drawer.id,
                    &drawer.content,
                    drawer.filed_at,
                );
                if self.vector_store_for(handle).is_some() {
                    self.fold_impatient_capture_centroids(handle, &drawer)
                        .map_err(|e| verb_fail("capture", format!("centroid fold failed: {e}")))?;
                }
            }
            WriteMode::Regular => {
                // Enqueue the drawer onto the Corpus's own ingest queue; the
                // Corpus drain worker ingests it and fires on_encoded → room
                // rollup. The queue stamp uses this write's instant; the drain
                // gets the drawer's filed date from the source record.
                // Hint drawers (AI_Charter_Hint room) are normal drawers and flow
                // through the normal encode path.
                if !drawer.content.is_empty() {
                    if let Some(corpus) = self.corpus_for(handle) {
                        // Enqueue a Drawer CHANGE REFERENCE
                        // — id/revision/digest — never the text. The drain
                        // worker resolves the CURRENT content by ID through
                        // the LocusKit-backed adapter at work time.
                        let job = ContentIndexJob {
                            kind: ContentIndexJobKind::Upsert,
                            content_id: drawer.id.clone(),
                            revision: 1,
                            digest: Some(content_digest(&drawer.content)),
                            cursor: None,
                        };
                        corpus
                            .enqueue_change(&job, now)
                            .map_err(|e| verb_fail("capture", format!("corpus enqueue_change failed: {e}")))?;
                    }
                }
            }
        }
        Ok(drawer)
    }
}
