//! `EstateCoordinator::drain_statuses_at`: Status of every long-running drain the estate addressed by
//! `handle` currently runs, at the caller's instant, for AI/operator monitoring (the
//! `moot_drain_status` tool and the `mootx01 query drain_status` CLI surface).
//! Over 150 lines: `drain_statuses_at` is one method; splitting its body would be a logic edit.

use super::*;

impl EstateCoordinator {
    /// Status of every long-running drain the estate addressed by `handle`
    /// currently runs, for AI/operator monitoring (the `moot_drain_status`
    /// tool and the `mootx01 query drain_status` CLI surface).
    ///
    /// The first drain is the corpus encode/ingest drain: it reports the
    /// queue depth (pending + in-flight encode jobs) and, as detail, the live
    /// encoded-chunk count so forward progress is visible while the queue
    /// drains. The row-debt lanes follow: `subject_backfill`, `span_encode`
    /// and `facts.vectors` (present only while their rider is registered or
    /// provisioned), and the always-present `fact_extraction`. A bare estate
    /// with no Corpus registered runs no encode drain, so its list carries
    /// only the always-present `fact_extraction` lane (drawers still owed
    /// extraction for the active recipe) beside any mounted or rider-gated
    /// lane.
    ///
    /// Read-only: assembles the report by OBSERVING each drain's frontiers; it
    /// never claims, drains, or mutates, so it is safe to poll while drains run.
    /// `now_millis` is the caller's instant in epoch milliseconds (SPEC I-8):
    /// the fact-extraction work status and the census lanes' ages are taken
    /// at it.
    ///
    /// Returns `Err(EstateNotOpen)` if the handle is stale.
    pub fn drain_statuses_at(
        &self,
        handle: &EstateHandle,
        now_millis: i64,
    ) -> Result<Vec<DrainStatus>, GeniusLocusKitError> {
        // Validate the handle up front so a stale handle surfaces EstateNotOpen
        // rather than silently returning an empty list — an empty list means
        // "this estate runs no drains", which must not be confused with a dead
        // handle.
        self.estate_for(handle)?;

        let mut statuses: Vec<DrainStatus> = Vec::new();

        // Drain 1 of N: the corpus encode/ingest drain, then its blocked lane.
        // Present only when a Corpus is registered for this estate (a
        // provisioned/wired estate). Future drains append their own entries
        // below these.
        if let Some(corpus) = self.corpus_kits.get(handle) {
            // Read once per poll: both lanes use it, and each read walks the
            // blocked map and prunes the records that have since been indexed.
            let blocked = corpus.ingest_blocked_owed().map_err(|e| {
                GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("corpus blocked count: {e}"),
                }
            })?;
            let (pending, in_flight) = corpus.ingest_queue_depth().map_err(|e| {
                GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("corpus ingest depth: {e}"),
                }
            })?;
            let encoded_chunks = corpus.count().map_err(|e| {
                GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("corpus chunk count: {e}"),
                }
            })?;
            // `pending` carries the queue depth PLUS the drawers owed an index
            // that no job covers (`encode_unqueued_owed`): a drawer with neither
            // index state nor a queue job is owed work the queue depth cannot
            // show, and reading idle there would let a settle loop pass with it
            // unindexed. While jobs are queued or claimed the lane is draining
            // already, so the count is skipped there (see
            // `encode_unqueued_owed_for_status`).
            let unqueued = self.encode_unqueued_owed_for_status(
                handle,
                pending,
                in_flight,
                encoded_chunks,
                blocked,
            )?;
            statuses.push(DrainStatus {
                name: DrainStatus::CORPUS_ENCODE_NAME.to_string(),
                pending: pending + unqueued,
                in_flight,
                detail: Some(if unqueued > 0 {
                    format!("encoded_chunks: {encoded_chunks}, unqueued: {unqueued}")
                } else {
                    format!("encoded_chunks: {encoded_chunks}")
                }),
                rejected: None,
            });

            // Drain 1b: the blocked-encode lane. Records the encode drain gave
            // up on are off both queue frontiers, so `corpus_encode` above
            // cannot show them; the engine's own count (read against the
            // durable index state, so a repaired record drops out) does.
            // Rendered only while non-zero.
            if blocked > 0 {
                statuses.push(DrainStatus {
                    name: DrainStatus::CORPUS_ENCODE_BLOCKED_NAME.to_string(),
                    pending: blocked,
                    in_flight: 0,
                    detail: Some(
                        "records the encode drain gave up on; run a reindex to index them"
                            .to_string(),
                    ),
                    rejected: None,
                });
            }
        }

        // No distillation lane: the distilled rendering is computed inline at
        // read time (Encoder Rerank contract sheet §9), so no row owes one.
        let estate = self.estate_for(handle)?;

        // Drain 3 of N: the dreaming queue. Rendered only when
        // the queue is MOUNTED (absent ≠ 0 — same honesty rule as the corpus
        // lane). `in_flight` is 0: the claim window is inside the dreamer's
        // own drain call, not observable from a non-claiming peek.
        // On a frozen handle the queue is transient for the handle, so a count
        // of 0 says nothing about the durable backlog.
        if let Some(dreaming_pending) = self.dreaming_queue_pending_count_for_gate(handle) {
            statuses.push(DrainStatus {
                name: DrainStatus::DREAMING_NAME.to_string(),
                pending: dreaming_pending,
                in_flight: 0,
                detail: Some("stream: dreaming".to_string()),
                rejected: None,
            });
        }

        // Drain 4 of N: subject backfill. Rendered ONLY while a
        // subject producer is registered (rider-gated). `pending` is the
        // NULL-only presence debt (`count_subject_debt`), a row-level
        // eligibility count; `in_flight` is 0 — sweeps are synchronous bounded
        // batches, never a queue.
        if let Some(producer) = self.subject_producers.get(handle) {
            let debt = estate
                .count_subject_debt_for_producer(&producer.regenerates_pipelines(), Some(producer.pipeline_version()))
                .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("count_subject_debt: {e}"),
                })?;
            let refused = estate
                .count_subject_refused(producer.pipeline_version())
                .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!("count_subject_refused: {e}"),
                })?;
            statuses.push(DrainStatus {
                name: DrainStatus::SUBJECT_BACKFILL_NAME.to_string(),
                pending: debt,
                in_flight: 0,
                detail: Some(format!(
                    "pipeline: {}, refused: {refused}{}",
                    producer.pipeline_version(),
                    self.subject_backfill_waits.borrow().get(handle).map(|w| w.detail_suffix()).unwrap_or_default(),
                )),
                rejected: None,
            });
        }

        // Drain 4 of N: span encode. This is row debt, not the corpus queue.
        // Rendered whenever the estate's embedding provider is the encoder,
        // loaded or not: a settle loop must see the debt even while no
        // encoder is registered, otherwise an estate with every drawer owed
        // reads as idle. The detail says which it is: `model: <id>` for a
        // registered encoder, followed by ` on <unit>` when the bulk lanes'
        // encoder reports where its model was loaded (` (fallback: <reason>)`
        // off the requested unit). These two lanes are bulk lanes: while
        // `encoder.bulk_compute_unit` equals `encoder.compute_unit` they share
        // the registered encoder; otherwise the bulk lanes' own encoder
        // reports, or, when none is held, ` on <bulk unit> (bulk lane, not
        // loaded)`. Otherwise the recorded active encoder_models
        // row decides between `encoder not loaded` (a row is recorded, its
        // model did not load) and the lane being off (no active row, or the
        // registry unreadable: no encoder is ever substituted, so nothing is
        // encoded until an active encoder is recorded). While the span-encoder
        // lane is dead for this open the detail is `encoder off: <cause>`, the
        // cause the lane-off line logged; it is read first.
        let dead_cause = self.span_encoder_lane_dead_cause(handle);
        let encoder = self.span_encoders.get(handle);
        let encoder_provisioned = matches!(
            estate.meta(Self::EMBEDDING_PROVIDER_META_KEY),
            Ok(Some(ref id)) if id == Self::ENCODER_PROVIDER_ID
        );
        if encoder.is_some() || encoder_provisioned || dead_cause.is_some() {
            let encoder_detail = match (dead_cause, encoder) {
                (Some(cause), _) => format!("encoder off: {cause}"),
                (None, Some(encoder)) => {
                    let placement = if self.encoder_compute_units.shares_one_encoder() {
                        encoder.compute_placement().map(|p| format!(" on {p}")).unwrap_or_default()
                    } else if let Some(BulkSpanEncoderSlot::Loaded(bulk)) = self.bulk_span_encoders.borrow().get(handle) {
                        bulk.compute_placement().map(|p| format!(" on {p}")).unwrap_or_default()
                    } else {
                        format!(" on {} (bulk lane, not loaded)", self.encoder_compute_units.bulk.as_str())
                    };
                    let lane = self.span_encoder_lanes.borrow().get(handle).cloned();
                    let failing = lane.and_then(|lane| lane.failing()).map(|f| f.detail_suffix()).unwrap_or_default();
                    format!("model: {}{placement}{failing}", encoder.spec().model_id)
                }
                (None, None) => match self.active_encoder_model_record(handle) {
                    Ok(None) => "encoder off: no active encoder recorded".to_string(),
                    Ok(Some(_)) => "encoder not loaded".to_string(),
                    Err(_) => "encoder off: active encoder record unreadable".to_string(),
                },
            };
            let debt = self.held_span_lane_debt(handle)?;
            statuses.push(DrainStatus {
                name: DrainStatus::SPAN_ENCODE_NAME.to_string(),
                pending: debt.drawers,
                in_flight: 0,
                detail: Some(encoder_detail.clone()),
                rejected: None,
            });
            statuses.push(DrainStatus {
                name: DrainStatus::FACT_VECTORS_NAME.to_string(),
                pending: debt.facts,
                in_flight: 0,
                detail: Some(encoder_detail),
                rejected: None,
            });
        }

        // `now_millis` is epoch ms, the unit `fact_extraction_work_status` and
        // `duty_census_lane` take, so it passes through unconverted.
        let facts = self.fact_extraction_work_status(handle, now_millis)?;
        // With the master preference off, or the fact-extraction gate refusing, nothing
        // is owed: the lane reads idle and says why, so a settle loop on an
        // estate that runs no extraction finishes.
        let extraction_off = self
            .provisioned_preference(handle, crate::EstatePreferenceKey::FactExtraction)
            .map(|value| value == crate::EstatePreferenceValue::Off)
            .unwrap_or(false)
            || !self.fact_extraction_permitted(handle)?;
        if extraction_off {
            statuses.push(DrainStatus {
                name: DrainStatus::FACT_EXTRACTION_NAME.to_string(),
                pending: 0,
                in_flight: 0,
                detail: Some("fact_extraction off".to_string()),
                rejected: None,
            });
        } else {
            statuses.push(DrainStatus {
                name: DrainStatus::FACT_EXTRACTION_NAME.to_string(),
                pending: facts.runnable + facts.retrying + facts.blocked,
                in_flight: facts.in_flight,
                detail: Some(facts.detail()),
                rejected: Some(facts.rejected),
            });
        }

        if self.corpus_kits.contains_key(handle) {
            let failure = |what: &str, e: String| GeniusLocusKitError::UnderlyingEstateFailure {
                reason: format!("{what}: {e}"),
            };
            let basis_owed = self.basis_retrain_owed(handle)
                .map_err(|e| failure("basis retrain owed", e.to_string()))?;
            let provider_owed = self.provider_train_owed(handle)
                .map_err(|e| failure("provider train owed", e.to_string()))?;
            statuses.push(DrainStatus {
                name: DrainStatus::RETRAIN_BASIS_NAME.to_string(), pending: usize::from(basis_owed || provider_owed), in_flight: 0,
                detail: Some("signal: lsa basis with ri".to_string()), rejected: None,
            });
            use crate::brain::duty_queue::DutyKind;
            for (name, kind, signal) in [
                (DrainStatus::WING_LEXICON_NAME, DutyKind::WingLexicon, "signal: ppmi wing lexicon"),
                (DrainStatus::ROOM_TOPICS_NAME, DutyKind::RoomTopics, "signal: nmf room topics"),
                (DrainStatus::LATTICE_SCORE_NAME, DutyKind::LatticeScore, "signal: lattice score"),
            ] {
                let (pending, detail) = self.duty_census_lane(handle, kind, signal, now_millis);
                statuses.push(DrainStatus {
                    name: name.to_string(), pending, in_flight: 0, detail: Some(detail), rejected: None,
                });
            }
        }

        Ok(statuses)
    }
}
