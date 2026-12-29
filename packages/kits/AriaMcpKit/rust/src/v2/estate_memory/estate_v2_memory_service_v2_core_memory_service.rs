//! Over 150 lines: the `V2CoreMemoryService` impl for `EstateV2MemoryService` is
//! one trait impl block, and `search_memories` alone is one body over 150 lines;
//! neither can be split without a logic edit.
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy,
    RecallOrigin,
};
use genius_locus_kit::{GLKResultsPackager, PackagerAnswerMode, WriteMode};
use locus_kit::{
    adjectives::{AdjectiveExportability, AdjectiveSensitivity},
    default_wings::DEFAULT_WING_NAME,
    drawer::Drawer,
    drawer_operational::{CaptureChannel, ContentKind, DrawerFeatureFlags},
    estate_types::LatticeAnchor,
    filter::{Filter, HydrationLevel, Ordering, RecallFrame},
    frames::CaptureFrame,
    provenance::{Channel, Sensitivity},
};
use std::collections::{BTreeMap, BTreeSet};
use locus_kit::id_binding::{id_key, id_spellings, texts_id_spellings};
use uuid::Uuid;

use crate::v2::read_under_grant_audit::ReadGate;

use crate::v2::core_memory::{
    V2AnswerMode, V2CompactMemory, V2CoreMemoryService,
    V2FiledMemory, V2FileMemoryRequest,
    V2Memory, V2MemoryDepth, V2MemoryFailure, V2MemoryGetRequest, V2MemoryOperationContext,
    V2MemorySearchRequest, V2MemorySearchResult, V2Placement, V2SearchAnswerBlock,
    V2SearchDoor, V2SearchFilter, V2SearchMediaType, V2SearchOrdering,
    V2SearchScoring, V2SearchTarget,
};

use super::admit_search_hits::admit_search_hits;
use super::admit_selected_drawers::admit_selected_drawers;
use super::content_kind::content_kind;
use super::exportability::exportability;
use super::failure::failure;
use super::parse_iso8601_ms::parse_iso8601_ms;
use super::placeholder_fetch::placeholder_fetch;
use super::placement_failure::placement_failure;
use super::recall_frame::recall_frame;
use super::sensitivity::sensitivity;
use super::v2_sensitivity::v2_sensitivity;
use super::EstateV2MemoryService;

use crate::surfaced_recall_ledger::SurfacedRecallLedger;

impl V2CoreMemoryService for EstateV2MemoryService<'_> {
    /// Every storage spelling is tried (`locus_kit::id_binding::id_spellings`):
    /// `mark_recall_used` matches trace rows by the stored drawer id, and the
    /// two ports write UUID text in different letter cases, so a lookup in one
    /// spelling alone matches nothing on an estate written by the other port. `note_usage` carries the rest of the
    /// contract — frozen postures take no persistent write, an id the caller
    /// already knew earns no reward, and the retention window is derived from
    /// the ledger's own surfaced_at rather than this dispatch's instant.
    fn mark_dereferenced(
        &self,
        context: &V2MemoryOperationContext,
        memory_ids: &[uuid::Uuid],
        ledger: &SurfacedRecallLedger,
    ) {
        let Ok(estate) = self.estate(context) else { return };
        for memory_id in memory_ids {
            for spelling in id_spellings(memory_id) {
                crate::interface_tools::note_usage(&spelling, estate, ledger, self.posture);
            }
        }
    }

    /// Files `request` as a new memory whose adder is `context.caller_identity`:
    /// the server identity on the public lane, the provider's name on the
    /// first-party lane, as the Swift port records it.
    fn file_memory(&self, context: &V2MemoryOperationContext, request: &V2FileMemoryRequest) -> Result<V2FiledMemory, V2MemoryFailure> {
        let estate = self.estate(context)?;
        let mut frame = CaptureFrame::new(
            request.content.clone(),
            CaptureChannel::Actuator,
            request.location.clone(),
            LatticeAnchor::udc("000"),
            context.caller_identity.clone(),
            "default",
        );
        frame.subject = Some(request.subject.clone());
        frame.wing = Some(request.wing.clone().unwrap_or_else(|| DEFAULT_WING_NAME.to_owned()));
        frame.sensitivity = request.sensitivity.map(sensitivity).unwrap_or(AdjectiveSensitivity::Normal);
        frame.exportability = request.exportability.map(exportability).unwrap_or(AdjectiveExportability::Private);
        frame.kind = request.kind.map(content_kind).unwrap_or(ContentKind::Prose);
        frame.provenance_channel = Channel::McpAgent;
        if let Some(raw) = &request.event_time {
            frame.event_time = Some(parse_iso8601_ms(raw).ok_or_else(|| failure("invalid_argument", "event_time must be an ISO-8601 instant"))?);
        }
        let drawer = estate.coord.lock().map_err(|_| failure("estate_unavailable", "The estate coordinator is unavailable."))?
            .capture_with_mode(
                &estate.handle,
                frame,
                context.now_millis,
                if request.impatient { WriteMode::Impatient } else { WriteMode::Regular },
            )
            .map_err(|error| failure("operation_failed", &format!("memory filing failed: {error:?}")))?;
        let names = estate.coord.lock().map_err(|_| failure("estate_unavailable", "The estate coordinator is unavailable."))?
            .try_resolve_drawer_node_names(&estate.handle, std::slice::from_ref(&drawer.parent_node_id))
            .map_err(placement_failure)?;
        let (wing, room) = names.get(&drawer.parent_node_id).cloned().unwrap_or_default();
        Ok(V2FiledMemory {
            memory_id: Uuid::parse_str(&drawer.id).map_err(|_| failure("invalid_estate_row", "The estate returned an invalid memory identity."))?,
            placement: V2Placement { wing, room },
            sensitivity: v2_sensitivity(drawer.adjective_sensitivity()),
            event_time_millis: drawer.event_time,
        })
    }

    fn search_memories(&self, context: &V2MemoryOperationContext, request: &V2MemorySearchRequest) -> Result<V2MemorySearchResult, V2MemoryFailure> {
        let estate = self.estate(context)?;

        // Build the filter chain: sensitivity ceiling first (from context),
        // then the explicit filter arg, then wing and media_type appended.
        let mut filters = context.sensitivity_ceiling
            .map(|v| vec![Filter::SensitivityAtMost(sensitivity(v))])
            .unwrap_or_default();
        // The call's start_date / end_date window: a frame
        // predicate before the fetch, never a score term.
        filters.extend(crate::v2::event_window::filters()
            .map_err(|e| failure("invalid_argument", &e.message))?);

        // Map typed filter to LocusKit Filter. All values have been validated at
        // decode; no unknown-value errors are possible here.
        if let Some(f) = request.filter {
            let filter = match f {
                V2SearchFilter::Unconfirmed   => Filter::Unconfirmed,
                V2SearchFilter::UserConfirmed => Filter::UserConfirmed,
                V2SearchFilter::Exportable    => Filter::Exportable,
                V2SearchFilter::Contained     => Filter::Contained,
                V2SearchFilter::Pinned        => Filter::HasFeatureFlag(DrawerFeatureFlags::IS_PINNED),
            };
            filters.push(filter);
        }

        // Optional `wing` argument: scopes recall to a single wing.
        // Empty string is accepted. Absent means all wings.
        if let Some(wing) = request.wing.as_deref() {
            filters.push(Filter::InWing(wing.to_string()));
        }

        // Map typed media_type to DrawerFeatureFlag. Values validated at decode.
        if let Some(mt) = request.media_type {
            let flag = match mt {
                V2SearchMediaType::Voice => DrawerFeatureFlags::HAS_VOICE,
                V2SearchMediaType::Image => DrawerFeatureFlags::HAS_IMAGE,
            };
            filters.push(Filter::HasFeatureFlag(flag));
        }

        let mut frame = RecallFrame::new(filters);
        frame.hydration_level = HydrationLevel::Full;
        frame.limit = Some(request.limit);

        // Map typed ordering to LocusKit Ordering. Values validated at decode.
        // "byRelevanceDesc" maps to ByEventTimeDesc: the scored unionBest path
        // already owns final relevance ordering.
        if let Some(ord) = request.ordering {
            frame.ordering = match ord {
                V2SearchOrdering::ByEventTimeDesc | V2SearchOrdering::ByRelevanceDesc => Ordering::ByEventTimeDesc,
                V2SearchOrdering::ByEventTimeAsc  => Ordering::ByEventTimeAsc,
                V2SearchOrdering::ByRoomAsc         => Ordering::ByRoomAsc,
            };
        }

        // Resolve the scoring via the front-door precedence chain:
        //   explicit door arg > explicit scoring arg > MatrixAware default.
        // All door and scoring values have been validated at decode.
        // `door:Guess` reads the provisioned DoorManifest because that requires
        // the estate handle and cannot run at decode time.
        let scoring: GLKRecallScoring = match request.door {
            Some(V2SearchDoor::Guess) => {
                estate.coord.lock()
                    .map_err(|_| failure("estate_unavailable", "The estate coordinator is unavailable."))?
                    .provisioned_door_config(&estate.handle)
                    .unwrap_or_default()
                    .scoring
            }
            Some(V2SearchDoor::Raw)            => GLKRecallScoring::Raw,
            Some(V2SearchDoor::Rrf)            => GLKRecallScoring::Rrf,
            Some(V2SearchDoor::MatrixAware)    => GLKRecallScoring::MatrixAware,
            Some(V2SearchDoor::Discriminative) => GLKRecallScoring::Discriminative,
            None => match request.scoring {
                Some(V2SearchScoring::Raw)            => GLKRecallScoring::Raw,
                Some(V2SearchScoring::Rrf)            => GLKRecallScoring::Rrf,
                Some(V2SearchScoring::MatrixAware)    => GLKRecallScoring::MatrixAware,
                Some(V2SearchScoring::Discriminative) => GLKRecallScoring::Discriminative,
                None => {
                    // Neither door nor scoring supplied: read per-corpus manifest,
                    // falls back to MatrixAware when no config is provisioned.
                    estate.coord.lock()
                        .map_err(|_| failure("estate_unavailable", "The estate coordinator is unavailable."))?
                        .provisioned_door_config(&estate.handle)
                        .unwrap_or_default()
                        .scoring
                }
            },
        };

        // Save the anchor UUID before resolving query text. The anchor must be
        // excluded from recall results after scoring (exclusion BEFORE packager so m1
        // top-margin and other gate signals are computed on non-anchor hits only).
        let anchor_id: Option<String> = match &request.target {
            V2SearchTarget::Near(id) => Some(id.to_string()),
            V2SearchTarget::Query(_) => None,
        };
        let query = match &request.target {
            V2SearchTarget::Query(query) => query.clone(),
            V2SearchTarget::Near(id) => {
                let anchor_frame = recall_frame(context, request.limit);
                // Every storage spelling of the id: the two ports write UUID
                // text in different letter cases, so the anchor is found
                // whichever port filed it.
                let spellings = id_spellings(id);
                let rows = estate.coord.lock().map_err(|_| failure("estate_unavailable", "The estate coordinator is unavailable."))?
                    .get_drawers_matching_frame(&estate.handle, &spellings, &anchor_frame)
                    .map_err(|error| failure("operation_failed", &format!("anchor lookup failed: {error:?}")))?;
                // The recall frame covers adjective sensitivity only.
                // Provenance sensitivity is a separate axis, and a
                // provenance-restricted row can pass the frame — so the same
                // predicate the search results and ordinary get already apply
                // is applied to the anchor BEFORE its content becomes the
                // query. Pivoting through a gated anchor would leak its
                // content-derived neighbours past the redaction boundary.
                //
                // An unauthorized anchor is reported exactly as an absent one:
                // the caller must not be able to tell which.
                rows.into_iter()
                    .find(|row| matches!(
                        Sensitivity::from_provenance_fail_closed(row.provenance),
                        Sensitivity::Normal | Sensitivity::Elevated
                    ))
                    .map(|row| row.content)
                    .ok_or_else(V2MemoryFailure::not_found)?
            }
        };

        let mut recall = GLKRecallRequest::new(
            frame,
            GLKRecallMode::UnionBest,
            scoring,
            request.limit,
            RecallFallbackPolicy::AllowDegraded,
            if self.posture.is_frozen() { RecallOrigin::Internal } else { RecallOrigin::External },
        ).with_query_text(query).with_trace_limit(request.limit);
        recall.door = Some("memory_search".to_owned());
        // The Shape names the calculation: an explicit `formula` (with its
        // parameter overrides) selects the Ranker formula for this call;
        // absent, the estate manifest and then the scoring strategy decide
        // (no Shape is passed).
        if let Some(formula) = &request.formula {
            recall.recall_shape = Some(
                genius_locus_kit::recall::RecallShape::new(std::collections::HashMap::new(), None)
                    .with_formula(formula)
                    .with_formula_parameters(request.formula_params.clone()));
        }
        // ADR-027 D3: the per-call `chest_diversity` modifier, `None` when
        // the call carried none (the estate preference decides).
        recall.chest_diversity = crate::v2::chest_diversity::value();

        // Optional `frontier_k`: per-call candidate-pool depth override.
        // The GLK engine clamps to [64, 256]; we do not clamp or reject here.
        // Absent means the engine default formula.
        if let Some(fk) = request.frontier_k {
            recall = recall.with_frontier_k(fk as usize);
        }

        let recall_pass = |recall: GLKRecallRequest| -> Result<_, V2MemoryFailure> {
            let mut result = estate.coord.lock().map_err(|_| failure("estate_unavailable", "The estate coordinator is unavailable."))?
                .recall_scored(&estate.handle, recall, context.now_millis)
                .map_err(|error| failure("operation_failed", &format!("memory search failed: {error:?}")))?;

            // Exclude the anchor from results before packager gate computation so
            // m1 (top-margin) and other signals reflect non-anchor hits only. Every
            // consumer downstream (packager, compact rows, discrimination, count) works
            // from the filtered list.
            // Compared by id_key, so the anchor is excluded whichever spelling
            // its row is stored in.
            if let Some(ref anchor) = anchor_id {
                let anchor_key = id_key(anchor);
                result.hits.retain(|h| id_key(&h.id) != anchor_key);
            }

            // Apply the public provenance boundary before any downstream consumer.
            // The packager derives citations, confidence signals, cutoff, rows, and
            // counts from this same authorized set.
            result.hits.retain(|hit| {
                hit.drawer.as_ref().is_some_and(|drawer| matches!(
                    Sensitivity::from_provenance_fail_closed(drawer.provenance),
                    Sensitivity::Normal | Sensitivity::Elevated
                ))
            });
            Ok(result)
        };
        let mut result = recall_pass(recall.clone())?;
        admit_search_hits(estate, context, &recall, &mut result, recall_pass);

        // PACKAGER: run the results packager for non-never modes. There is no
        // GroundedSynthesis seam here, so composed_answer is always None and the
        // answer block carries an empty answer text. The packager computes
        // m1/m2/m3/m4 gate signals and the cliff cutoff; answer:never fast path →
        // rows unchanged, no answer block.
        let answer_mode = match request.answer {
            Some(V2AnswerMode::Always) => PackagerAnswerMode::Always,
            Some(V2AnswerMode::Auto)   => PackagerAnswerMode::Auto,
            _                          => PackagerAnswerMode::Never,
        };
        let tuning = estate.coord.lock()
            .map_err(|_| failure("estate_unavailable", "The estate coordinator is unavailable."))?
            .provisioned_recall_tuning(&estate.handle)
            .unwrap_or_default()
            .packager_thresholds();
        let packaged = GLKResultsPackager::new().package(&result, answer_mode, None, tuning);

        // Convert packager output rows to V2CompactMemory. For answer:never the rows
        // equal all hits; for non-never the packager may apply cliff cutoff.
        let query_text: Option<&str> = match &request.target {
            V2SearchTarget::Query(q) => Some(q.as_str()),
            _ => None,
        };
        let rows: Vec<V2CompactMemory> = packaged.rows.iter().filter_map(|hit| {
            let drawer = hit.drawer.as_ref()?;
            if !matches!(
                Sensitivity::from_provenance_fail_closed(drawer.provenance),
                Sensitivity::Normal | Sensitivity::Elevated
            ) {
                return None;
            }
            let memory_id = Uuid::parse_str(&drawer.id).ok()?;
            let provenance = Some(format!("{:?}", drawer.source_type()).to_lowercase());
            Some(V2CompactMemory {
                memory_id,
                event_time: Some(crate::result_composer::iso8601_flex(drawer.event_time)),
                subject: drawer.subject.clone(),
                score: Some(hit.score.final_score as f64),
                provenance,
                // context carries the drawer's subject so every compact search row
                // exposes the one-sentence assertion the user filed.
                context: drawer.subject.clone(),
                // The passage that matched the query, a breadcrumb into the
                // memory; the rank is the computed match.
                excerpt: (!drawer.content.is_empty())
                    .then(|| crate::v2::render::matching_excerpt(&drawer.content, query_text)),
                fetch: placeholder_fetch(memory_id),
            })
        }).collect();

        // Convert GLKAnswerBlock to V2SearchAnswerBlock for non-never modes.
        let answer_block = packaged.answer_block.map(|block| {
            let confidence = match block.confidence_level {
                genius_locus_kit::PackagerConfidenceLevel::Confident   => "confident",
                genius_locus_kit::PackagerConfidenceLevel::Intermediate => "intermediate",
                genius_locus_kit::PackagerConfidenceLevel::Weak        => "weak",
            }.to_owned();
            V2SearchAnswerBlock {
                text: block.answer,
                confidence,
                citation_ids: block.citation_ids,
                signals_m1: block.signals.m1,
                signals_m2: block.signals.m2,
                signals_m3: block.signals.m3,
                signals_m4: block.signals.m4,
            }
        });

        // Propagate degradation signal so execute_memory_search can emit the
        // "retrieval: degraded" control line. The rrf door on unionBest always
        // records at least one stage; matrixAware runs clean.
        // The span rerank stage's registration, so discrimination can cap a
        // high verdict on a lexical-only ranking. Read through the coordinator
        // because only it knows which stages are mounted.
        let span_rerank_registered = estate
            .coord
            .lock()
            .map(|coord| coord.is_span_rerank_registered(&estate.handle))
            .unwrap_or(true);
        Ok(V2MemorySearchResult {
            rows,
            answer_block,
            degraded_stages: result.degraded_stages.clone(),
            span_rerank_registered,
        })
    }

    fn get_memories(&self, context: &V2MemoryOperationContext, request: &V2MemoryGetRequest) -> Result<Vec<V2Memory>, V2MemoryFailure> {
        let estate = self.estate(context)?;
        // UUID references are canonical lowercase at the v2 boundary, while
        // the two ports store UUID text in different letter cases. Each
        // requested id is looked up in its exact storage spellings
        // (`locus_kit::id_binding::texts_id_spellings`) and nothing wider:
        // this dereference is a keyed read, never a listing or a
        // case-insensitive scan.
        let requested_texts: Vec<String> = request.memory_ids.iter().map(Uuid::to_string).collect();
        let ids = texts_id_spellings(&requested_texts);
        let rows = estate.coord.lock().map_err(|_| failure("estate_unavailable", "The estate coordinator is unavailable."))?
            .get_drawers_matching_frame(&estate.handle, &ids, &recall_frame(context, ids.len()))
            .map_err(|error| failure("operation_failed", &format!("memory fetch failed: {error:?}")))?;
        let mut requested = BTreeSet::new();
        let mut requested_order = Vec::new();
        for memory_id in &request.memory_ids {
            if requested.insert(*memory_id) {
                requested_order.push(*memory_id);
            }
        }
        let mut selected = BTreeMap::<Uuid, &Drawer>::new();
        let mut ambiguous = BTreeSet::<Uuid>::new();
        for drawer in &rows {
            if !matches!(
                Sensitivity::from_provenance_fail_closed(drawer.provenance),
                Sensitivity::Normal | Sensitivity::Elevated
            ) {
                continue;
            }
            let memory_id = Uuid::parse_str(&drawer.id)
                .map_err(|_| failure("invalid_estate_row", "The estate returned an invalid memory identity."))?;
            if !requested.contains(&memory_id) {
                continue;
            }
            if let Some(existing) = selected.get(&memory_id) {
                if existing.id != drawer.id {
                    ambiguous.insert(memory_id);
                }
            } else {
                selected.insert(memory_id, drawer);
            }
        }
        let mut gate = ReadGate::new(
            Uuid::from_bytes(estate.handle.estate_uuid), context.grant_id, context.sensitivity_ceiling.is_some(),
        );
        admit_selected_drawers(estate, context, &mut gate, &requested_order, &ambiguous, &mut selected);

        // depth:full may request up to 50 memories. Snapshot active tunnels once
        // for the batch, then select each drawer's rows in memory; do not rescan
        // the entire estate for every requested id.
        let all_active_tunnels = if request.depth == V2MemoryDepth::Full && !selected.is_empty() {
            Some(estate.coord.lock()
                .map_err(|_| failure("estate_unavailable", "The estate coordinator is unavailable."))?
                .all_active_tunnels(&estate.handle)
                .map_err(|e| failure("operation_failed", &format!("tunnel fetch failed: {e:?}")))?)
        } else {
            None
        };

        requested_order.iter().filter_map(|memory_id| {
            (!ambiguous.contains(memory_id)).then(|| selected.get(memory_id))
                .flatten().map(|drawer| {
                    // Tunnel rows are only included for depth:full. depth:subject and
                    // depth:distilled carry no tunnels.
                    let tunnels = if request.depth == V2MemoryDepth::Full {
                        self.load_tunnels(
                            estate,
                            all_active_tunnels.as_deref().unwrap_or_default(),
                            &drawer.id,
                            context,
                            &mut gate,
                        )
                            .unwrap_or_default()
                    } else {
                        Vec::new()
                    };
                    self.record(estate, drawer, tunnels)
                })
        }).collect()
    }
}
