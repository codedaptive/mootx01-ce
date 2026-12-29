//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    /// `seed_if_absent` names who is calling. `true` is the estate open
    /// (provision and serve, through `apply_provisioned_embedding_provider`
    /// from `wire_substores`): the one place the bundled row is seeded when
    /// the registry holds no active row, and the seed is recorded in the
    /// registry. `false` is every other caller: a frozen open
    /// (`apply_existing_provisioned_embedding_provider`), which never mutates
    /// the estate, and the install and upgrade model step
    /// (`activate_span_encoder_if_provisioned`), which read the record as it
    /// stands.
    ///
    /// Dead lane: while the span-encoder lane is dead for this open
    /// (`span_encoder_lane_dead_cause`) this returns at once, so nothing loads
    /// beside a stuck call. A lane-fatal load error (`DeadlineExceeded`,
    /// `ModelDead`) turns the lane off with the step `load`
    /// (`turn_span_encoder_lane_off`); any other load error leaves no encoder
    /// with one log line, and the span-encode lane off until a later
    /// activation or registration. The
    /// loaded encoder is registered watched (`watched_span_encoder`), so a
    /// lane-fatal error from its encodings turns the lane off too.
    pub fn activate_span_encoder(&mut self, handle: &EstateHandle, seed_if_absent: bool) {
        if self.span_encoder_lane_dead_cause(handle).is_some() {
            return;
        }
        // Seed before reading, at open only: an estate whose manifest names
        // the encoder is encoder-active from its first open. Upgrade never
        // creates content; seeding belongs to provision and serve. The span rows
        // are the span-encode standing signal's work and drain in the background,
        // so the open stays fast.
        // A seed failure is logged and activation reads the registry as it
        // stands.
        if seed_if_absent {
            match self.seed_default_encoder_model_if_absent(handle) {
                Ok(true) => eprintln!(
                    "mootx01 encoder: estate {} seeded {} as the active encoder_models row",
                    uuid_to_str(&handle.estate_uuid),
                    EncoderModelSeed::MODEL_ID,
                ),
                Ok(false) => {}
                Err(e) => eprintln!(
                    "mootx01 encoder: estate {} could not seed the default encoder_models row ({e:?}); \
                     activation reads the registry as it stands",
                    uuid_to_str(&handle.estate_uuid),
                ),
            }
        }
        let spec = match self.active_encoder_model_record(handle) {
            Ok(Some(row)) => crate::span_rerank::encoder_spec_from_row(&row),
            Ok(None) => {
                self.log_encoder_lane_off(
                    handle,
                    "no active encoder recorded; no span encoder registered and nothing encoded",
                );
                return;
            }
            // The handle is not in the estate registry (closed, or never opened): there
            // is no open to hold the lane-off record for, and `close` has
            // already cleared the once-set. Recording it here would leak the
            // handle past its close, so this returns without logging.
            Err(VerbDispatchError::EstateNotOpen { .. }) => return,
            Err(error) => {
                self.log_encoder_lane_off(
                    handle,
                    &format!(
                        "active encoder record unreadable ({error}); no span encoder registered and nothing encoded"
                    ),
                );
                return;
            }
        };
        let Some(dir) = self.model_directory_resolver.model_dir_for(&spec.model_id) else {
            self.log_encoder_lane_off(
                handle,
                &format!(
                    "no model directory for {}; no span encoder registered and recall runs lexical-only",
                    spec.model_id
                ),
            );
            return;
        };
        let batch = self.provisioned_encoder_batch(handle);
        // `MOOTX01_ENCODE_THREADS`: seam calls the span encoder runs at once
        // (CorpusKit `configured_encode_threads`). Named on stderr with the
        // batch so a benchmark log records the pace it ran at.
        let threads = corpus_kit::encoder::configured_encode_threads();
        let loaded = self.make_span_encoder(&spec, self.encoder_compute_units.compute, &dir, batch, threads);
        match loaded {
            Ok(encoder) => {
                let placement = crate::encoder_placement::EncoderPlacementReport::from_placement(
                    crate::encoder_placement::EncoderPlacementKind::Span,
                    crate::encoder_compute_units::EncoderLane::Recall,
                    spec.model_id.clone(),
                    self.encoder_compute_units.compute,
                    encoder.compute_placement(),
                );
                eprintln!(
                    "mootx01 encoder: estate {} {} batch {batch} threads {threads} on {}{}",
                    uuid_to_str(&handle.estate_uuid),
                    spec.model_id,
                    placement.unit.as_str(),
                    placement.fallback_reason.as_deref().map(|reason| format!(" (fallback: {reason})")).unwrap_or_default()
                );
                let encoder = self.watched_span_encoder(handle, encoder);
                self.span_encoders.insert(*handle, Arc::clone(&encoder));
                // The recall stage reads spans from the estate's VectorStore
                // under the encoder's model id; without a registered store
                // there is nothing to rerank against, so only the duty-side
                // encoder stays.
                if let Some(store) = self.vector_stores.get(handle).cloned() {
                    let head = self.provisioned_encoder_head(handle);
                    self.register_span_rerank(
                        handle,
                        Arc::new(crate::span_rerank::SpanEncoderQuerySeam(encoder)),
                        Arc::new(crate::span_rerank::SynapseSpanVectorReader(store)),
                        head,
                    );
                } else {
                    eprintln!(
                        "mootx01 encoder: estate {} no vector store registered; span rerank stage not registered",
                        uuid_to_str(&handle.estate_uuid)
                    );
                }
                eprintln!(
                    "mootx01 encoder: estate {} activated {} from {}",
                    uuid_to_str(&handle.estate_uuid),
                    spec.model_id,
                    dir.display()
                );
            }
            Err(e) if crate::span_encoder_lane_fault::is_lane_fatal(&e) => {
                let cause = crate::span_encoder_lane_cause::span_encoder_lane_cause("load", &e);
                self.turn_span_encoder_lane_off(handle, &spec, cause);
            }
            Err(e) => eprintln!(
                "mootx01 encoder: estate {} {} unavailable ({e}); recall runs lexical-only",
                uuid_to_str(&handle.estate_uuid),
                spec.model_id
            ),
        }
    }
}
