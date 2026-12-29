//! `EstateCoordinator::capture_batch`: Bulk-capture `frames` into the estate in a single source
//! transaction.
//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    // MARK: - capture_batch

    /// Bulk-capture `frames` into the estate in a single source transaction.
    ///
    /// Use epoch milliseconds narrowed with
    /// `substrate_types::epoch_millis::epoch_millis_from_secs` (round to nearest)
    /// for `now`, as for the duty census cursor; truncation can make the census
    /// skip a capture. Each audit HLC is seeded from the frame's `capture_date`,
    /// or `now` if absent; the store clock can retain a later physical time or
    /// advance the logical count. See `capture` for the cursor rule.
    ///
    /// All frames are FDC-classified upfront (same one-door classification as
    /// `capture_with_mode`). LocusKit wraps all drawer writes in one transaction;
    /// a refused batch rolls it back, so no drawer, flip, tunnel or audit event of
    /// the batch is written, including those of valid frames that preceded the
    /// refusal. Wing and room nodes LocusKit creates on demand before the
    /// transaction stay (LOCUSKIT_SPEC B-1a); node creation is idempotent, so
    /// re-running the frames one at a time is safe.
    ///
    /// LocusKit errors from the batch write are remapped through `remap` as for `capture`:
    /// `NotSupported`, or an `InvalidContent` whose detail contains "not yet
    /// implemented", becomes `VerbError::NotSupportedByEstate`; an ever-accepted
    /// refusal (LocusKit S-3) becomes `VerbError::EverAcceptedRefused`; every other
    /// discipline violation becomes `VerbError::DisciplineViolation` with raw
    /// `from`/`to` states; a storage failure becomes
    /// `VerbError::UnderlyingStorageFailure` with its `StorageErrorClass` and the
    /// storage error's Display text, as in Swift; other failures become
    /// `VerbError::UnderlyingEstateFailure` with the Display reason. A
    /// `StorageError::TransactionConflict` has class `TransactionConflict` and
    /// reason `transaction conflict: <detail>`.
    ///
    /// The wing-lexicon fold runs after the batch commits, so its failure leaves
    /// the drawers stored. It is a `SignalReadError`, returned as
    /// `VerbError::UnderlyingEstateFailure` with its Display text: `signal read
    /// failed: ` and the inner error's Display text. A conflict while marking a
    /// wing dirty reads
    /// `signal read failed: Storage("transaction conflict: <detail>")`: the
    /// fold's conflict reaches the caller as text only, with no class.
    ///
    /// The encode queue is intentionally skipped: bulk import paths (`moot_palace_import`,
    /// `moot_vault_import`) follow batch capture with `moot_reindex` + `moot_dream`,
    /// which hydrate the BM25 and vector lanes in bulk. Enqueueing N encode jobs
    /// during import would merely duplicate that work.
    ///
    /// An empty `frames` slice is a no-op that returns an empty Vec without
    /// touching the database.
    pub fn capture_batch(
        &mut self,
        handle: &EstateHandle,
        frames: Vec<CaptureFrame>,
        now: i64,
    ) -> Result<Vec<Drawer>, VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        if frames.is_empty() {
            return Ok(Vec::new());
        }
        // Validate the handle before any write.
        if !self.storages.contains_key(handle) {
            return Err(VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid });
        }
        // Batch capture must preserve the same lattice anchoring guarantee as
        // the normal capture path: classifiable sentinel frames are anchored
        // before storage so latticeSubtree grants never authorize them under
        // the wrong UDC scope. Explicit non-sentinel anchors are preserved.

        // Parallel FDC classify.
        //
        // The classify loop is string/hashmap bound, so a serial pass over a large
        // import (tens of thousands of drawers) would pin one core. Fan it across
        // cap workers: each frame is independent, and
        // eidetic_lib::lookup_no_record_with_kind is a pure read over the
        // immutable pinned codebook — concurrent calls are safe
        // (OnceLock + RwLock<Arc<…>>).
        //
        // The lookup never records, so novel tokens from batch import content
        // are NOT accumulated into SHARED_NOVEL_CACHE and do NOT flush to
        // plaintext pool files — same guarantee as capture_with_mode in
        // intake.rs.
        //
        // Results gathered by index, giving byte-identical output to the serial
        // version. Serial fast-path for small batches avoids thread spawn overhead.
        // Shape mirrors CorpusKit's embed_concurrency_cap + thread::scope fan-out.

        // Nested classify helper — pure over the pinned codebook, no capture needed.
        fn classify_one_frame_for_batch(frame: CaptureFrame) -> CaptureFrame {
            if frame.lattice_anchor.udc_code == crate::intake::UNCLASSIFIED_SENTINEL
                && !frame.content.is_empty()
            {
                // Non-recording lookup: batch import content must not leak novel
                // tokens into the plaintext pool pipeline (same rationale as
                // capture_with_mode in intake.rs).
                let content_kind = if frame.kind == ContentKind::Code {
                    lattice_lib::FdcContentKind::Code
                } else {
                    lattice_lib::FdcContentKind::Text
                };
                let anchor = eidetic_lib::lookup_no_record_with_kind(&frame.content, content_kind);
                if anchor.code.is_empty() {
                    frame
                } else {
                    let mut f = frame;
                    f.lattice_anchor = LatticeAnchor {
                        udc_code: anchor.code,
                        udc_facets: f.lattice_anchor.udc_facets.clone(),
                        wikidata_qid: anchor.wikidata_qid,
                        wikidata_qids_secondary: f.lattice_anchor.wikidata_qids_secondary.clone(),
                    };
                    f
                }
            } else {
                frame
            }
        }

        let cap = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);

        let classified: Vec<CaptureFrame> = if frames.len() <= cap {
            // Serial fast-path: avoid thread spawn overhead for small batches.
            frames.into_iter().map(classify_one_frame_for_batch).collect()
        } else {
            // Fan-out across cap workers, chunked. Chunk size == cap keeps exactly
            // cap threads in flight per barrier — same shape as CorpusKit's Rust
            // embed fan-out. thread::scope borrows from the current stack; no Arc.
            // Results gathered by index for byte-identical output order.
            let mut frames_opt: Vec<Option<CaptureFrame>> =
                frames.into_iter().map(Some).collect();
            let n = frames_opt.len();
            let mut results: Vec<Option<CaptureFrame>> = (0..n).map(|_| None).collect();
            let mut start = 0;
            while start < n {
                let end = (start + cap).min(n);
                std::thread::scope(|s| {
                    let mut handles: Vec<(usize, std::thread::ScopedJoinHandle<'_, CaptureFrame>)> =
                        Vec::with_capacity(end - start);
                    for i in start..end {
                        let frame = frames_opt[i]
                            .take()
                            .expect("each frame taken exactly once");
                        handles.push((i, s.spawn(move || classify_one_frame_for_batch(frame))));
                    }
                    for (i, handle) in handles {
                        results[i] =
                            Some(handle.join().expect("FDC classify thread panicked"));
                    }
                });
                start = end;
            }
            results.into_iter().map(|r| r.unwrap()).collect()
        };

        // Quiesce check BEFORE any write. `estate_for_verb` returns
        // `EstateQuiesced` when the mount state is Quiesced or Draining, so a
        // quiesced estate takes no batch write at all.
        let estate = self.estate_for_verb(handle)?;
        // Delegate to estate-level capture_batch which omits per-drawer
        // rollup_merkle_roots. Single-item self.capture()
        // would fire rollup on every frame — O(N²) on 37K drawers. It writes
        // every drawer in ONE source transaction and commits on success;
        // a refusal rolls back every drawer, flip, tunnel and audit event of
        // the batch (wing and room nodes created on demand before it stay).
        // Remap as for capture so the caller receives the typed refusal and
        // its raw state values, or UnderlyingStorageFailure with the storage
        // failure's class.
        let drawers = estate
            .capture_batch(classified, now)
            .map_err(|e| remap("captureBatch", &uuid_to_str(&handle.estate_uuid), e))?;
        // SSC facts (contract sheet §6) for every imported drawer, written
        // after the batch commit and before the caller's `moot_reindex` builds
        // the BM25 documents from the column. The facts are a pure function of
        // content, so they are computed with the same fan-out as the classify
        // pass above.
        let facts: Vec<Option<String>> = if drawers.len() <= cap {
            drawers.iter().map(|d| crate::brain::enrichment_stage::facts(&d.content)).collect()
        } else {
            let mut out: Vec<Option<String>> = Vec::with_capacity(drawers.len());
            for chunk in drawers.chunks(cap) {
                let chunk_out: Vec<Option<String>> = std::thread::scope(|scope| {
                    let handles: Vec<_> = chunk
                        .iter()
                        .map(|d| scope.spawn(|| crate::brain::enrichment_stage::facts(&d.content)))
                        .collect();
                    handles.into_iter().map(|h| h.join().expect("facts worker")).collect()
                });
                out.extend(chunk_out);
            }
            out
        };
        // One write per drawer, each its own statement:
        // a drawer whose write fails is logged and skipped, and the others
        // still land on every backend (on PostgreSQL a failed statement would
        // abort a shared transaction and with it every later write).
        for (drawer, value) in drawers.iter().zip(facts.iter()) {
            if drawer.content.is_empty() {
                continue;
            }
            if let Err(e) = estate.set_ssc_facts_at(&drawer.id, value.as_deref(), now) {
                eprintln!("[glk] ssc_facts write failed for imported drawer {}: {e:?}", drawer.id);
            }
        }
        for drawer in &drawers {
            self.fold_wing_lexicon_mutation(handle, None, Some(drawer), now)
                .map_err(|e| VerbError::UnderlyingEstateFailure { verb: "captureBatch".into(), reason: e.to_string() })?;
        }
        Ok(drawers)
    }
}
