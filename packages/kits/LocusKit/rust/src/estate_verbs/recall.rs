// One function of 371 lines (Estate::recall); it stays whole under the small-files conversion's no-logic-change rule.

use crate::bitmap_evaluator::BitmapEvaluator;
use crate::drawer::Drawer;
use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::recall_stream::RecallStream;
use crate::filter::{HydrationLevel, RecallFrame};
use crate::recall_trace_item::RecallTraceItem;
// `recalled_at` on recall-trace rows is TEXT, written through the public
// PersistenceKit codec (LOCUSKIT_SPEC I-7).
use persistence_kit::timestamp::format_iso8601;
use uuid::Uuid;
use super::RECALL_CANDIDATE_CAP;
use super::recall_stage;

impl Estate {
    // -----------------------------------------------------------------------
    // recall
    // -----------------------------------------------------------------------

    /// Recall rows matching the filter chain. Per spec § 7.8.1 / § 7.9.
    ///
    /// Fetches the non-tombstoned drawer set (`tombstoned_at == None`)
    /// from the substrate and hands it to `BitmapEvaluator::evaluate`,
    /// which applies default-filter insertion (§ 7.9.5), bitmap-tier
    /// predicates (§ 7.9.2 / § 7.9.3), structured-tier filters
    /// (§ 7.9.4 step 3), content-tier filters (§ 7.9.4 step 4),
    /// ordering, and historical reconstruction (§ 7.9.6).
    ///
    /// This method is **non-throwing**: an internal-read failure (the bounded
    /// scan, room-fingerprint enumeration, a surviving room's drawer read, or
    /// the bitmap evaluator) is SURFACED as a named stage on
    /// `RecallStream::degraded_stages` rather than collapsing to a
    /// genuine-looking empty result. A GENUINE-EMPTY estate (every read
    /// succeeded, no rows matched) returns an empty stream with EMPTY
    /// `degraded_stages`; a FAILED read returns an empty (or short) stream with
    /// the failing stage named — so the two are distinguishable. Callers that
    /// need the rows behind a fault go through the substrate directly; callers
    /// that need only to tell failed-from-empty read `degraded_stages()`.
    /// Spec § 7.8.1 / LOCUSKIT SPEC § 5 B-3.
    ///
    /// Trace rows are written only when the caller opts in via
    /// `frame.trace_limit`. `None` (the default) writes ZERO trace rows —
    /// internal scans, VaultBridge scans, and any other non-reward caller do
    /// not participate in the reward cycle. `Some(n)` writes at most the first
    /// `min(n, filtered.len())` surfaced rows, whose `RecallTraceItem.used`
    /// the reward source reads (NEURONKIT_SPEC § 9 C-15). A trace-insertion failure does
    /// not change the rows returned; it is named on `degraded_stages` as
    /// `recall.trace_write_failed`.
    ///
    /// `now` is stamped once at the verb boundary per the deterministic-clock
    /// rule (CLAUDE.md). The trace rows record `recalled_at` so the reward sweep
    /// can group rows by recall session.
    pub fn recall(&self, frame: RecallFrame, now: i64) -> RecallStream {
        // ----------------------------------------------------------------
        // Bounded scan, no-blob projection, opt-in trace.
        //
        // Scan bound: max(frame.limit.unwrap_or(0), RECALL_CANDIDATE_CAP).
        // Director-style callers (limit ~20) keep the 256-row floor; explicit
        // large-limit callers (e.g. VaultBridge limit 10_000_000) get a true
        // full scan so no drawer is silently truncated. A bound of 256 applied
        // to every limit would truncate a limit above 256, so a full-estate
        // scan would miss drawers #257 onward.
        //
        // No-blob projection: when the filter chain has no content-tier
        // predicate AND the caller does not need the blob (hydration != Full),
        // the scan projects away the content column via
        // all_drawers_bounded_projected_desc, so a `.structured` caller receives
        // content == "" on this path. Event-time ties still use the body for
        // ordering: the evaluator reads only admitted tied rows holding "",
        // without changing returned content. A content predicate or a `.full`
        // caller uses the blob-loading scan for filtering or returned bodies.
        //
        // Opt-in trace: written only when frame.trace_limit is Some(n), bounded
        // to min(n, filtered.len()) surfaced rows. One batch insert.
        // ----------------------------------------------------------------

        let scan_bound = frame.limit.unwrap_or(0).max(RECALL_CANDIDATE_CAP);

        // Internal-read failures are SURFACED on the stream's degraded_stages,
        // not silently swallowed to an empty result. A failed read produces an
        // empty candidate set for a reason OTHER than "no matches"; recording
        // the named stage lets the GLK consumer tell a FAILED recall from a
        // GENUINE-EMPTY estate (spec § 7.8.1). `recall` stays non-throwing.
        let mut degraded_stages: Vec<String> = Vec::new();

        // Consume the single-use fault seam once at the top (test/test-seams
        // builds only). `forced` is always `None` in a production build.
        #[cfg(any(test, feature = "test-seams"))]
        let forced = self.take_test_force_internal_read_error();
        #[cfg(not(any(test, feature = "test-seams")))]
        let forced: Option<()> = None;
        // Per-read forced-fault predicates. In production `forced` is `()`-typed
        // and these are always false, so the optimizer drops the branches.
        #[cfg(any(test, feature = "test-seams"))]
        let force_live_rows = forced == Some(crate::estate::RecallInternalRead::LiveRows);
        #[cfg(any(test, feature = "test-seams"))]
        let force_room_fingerprints =
            forced == Some(crate::estate::RecallInternalRead::RoomFingerprints);
        #[cfg(any(test, feature = "test-seams"))]
        let force_room_drawer = forced == Some(crate::estate::RecallInternalRead::RoomDrawerRead);
        #[cfg(any(test, feature = "test-seams"))]
        let force_bitmap_eval = forced == Some(crate::estate::RecallInternalRead::BitmapEval);
        // Trace-WRITE fault: fires AFTER reads + eval succeed, so a forced
        // `.traceWrite` yields a populated result WITH the
        // `recall.trace_write_failed` stage (recall stays non-throwing).
        #[cfg(any(test, feature = "test-seams"))]
        let force_trace_write = forced == Some(crate::estate::RecallInternalRead::TraceWrite);
        #[cfg(not(any(test, feature = "test-seams")))]
        let (
            force_live_rows,
            force_room_fingerprints,
            force_room_drawer,
            force_bitmap_eval,
            force_trace_write,
        ) = {
            let _ = forced;
            (false, false, false, false, false)
        };

        // The scan needs bodies for content predicates or Full returned rows.
        // Otherwise it projects them away; the evaluator separately reads bodies
        // for admitted event-time ties as ordering keys, not returned content.
        let needs_content_for_filter =
            BitmapEvaluator::chain_has_content_predicate(&frame.filter_chain);
        let caller_needs_blob = frame.hydration_level == HydrationLevel::Full;

        // Scope-first candidate load (spec B-11a): a chain that names a wing
        // reads that wing's drawers (its rooms and chests) as the candidate
        // set, uncapped — the wing IS the scope. The bounded newest-first scan
        // below is the estate-wide read; applied first, it would leave every
        // drawer outside the newest `scan_bound` invisible to a wing-scoped
        // recall on a large estate, where a wing's drawers can all fall outside
        // the newest window. The filter chain still runs over the loaded rows.
        let wing_scope = BitmapEvaluator::wing_scope(&frame.filter_chain);
        // Scope-first candidate load by identity (spec B-11b): a chain that
        // names an id set reads exactly those rows as the candidate set; the
        // bounded scan below would otherwise widen until the whole estate was
        // walked for a scope of a few hundred ids. The chain still runs over
        // the loaded rows, so a wing named beside the id set narrows it.
        let id_scope = BitmapEvaluator::id_scope(&frame.filter_chain);
        let candidates: Vec<Drawer> =
            if let Some(ids) = id_scope {
                if force_live_rows {
                    degraded_stages.push(recall_stage::LIVE_ROWS_READ_FAILED.to_string());
                    Vec::new()
                } else {
                    // The scope was lowercased by `id_scope`; the store holds
                    // each id in its writer's case. A UUID id is asked for in
                    // both spellings (`texts_id_spellings`); any other id is
                    // asked for as given and uppercased, so an uppercase
                    // non-UUID id still loads.
                    let spellings: Vec<String> = crate::id_binding::texts_id_spellings(
                        &ids.iter().flat_map(|id| [id.clone(), id.to_uppercase()]).collect::<Vec<_>>(),
                    );
                    let refs: Vec<&str> = spellings.iter().map(String::as_str).collect();
                    // A recall scope is a set, unlike the repeat-preserving
                    // Estate batch facade: load each physical candidate once.
                    match self.store.get_drawers(&refs) {
                        Ok(rows) => rows.into_iter().filter(|d| d.tombstoned_at.is_none()).collect(),
                        Err(_) => {
                            degraded_stages.push(recall_stage::LIVE_ROWS_READ_FAILED.to_string());
                            Vec::new()
                        }
                    }
                }
            } else if let Some((wing, room)) = wing_scope {
                if force_live_rows {
                    degraded_stages.push(recall_stage::LIVE_ROWS_READ_FAILED.to_string());
                    Vec::new()
                } else {
                    let scoped = match &room {
                        Some(room) => self.store.drawers_in_wing_room(&wing, room),
                        None => self.store.drawers_in_wing(&wing),
                    };
                    match scoped {
                        Ok(rows) => rows.into_iter().filter(|d| d.tombstoned_at.is_none()).collect(),
                        Err(_) => {
                            degraded_stages.push(recall_stage::LIVE_ROWS_READ_FAILED.to_string());
                            Vec::new()
                        }
                    }
                }
            } else if BitmapEvaluator::chain_has_prunable_filter(&frame.filter_chain) {
                // Fingerprint-pruning path: walk surviving rooms and fetch their
                // rows (spec § 7.9.4 step 1).
                //
                // 1. Enumerate room-level container fingerprints.
                // 2. For each room, check the wing-level rollup first (cached in a
                //    local map). If the wing rollup fails `container_survives` the
                //    entire wing is skipped without fetching individual rooms.
                // 3. If the wing survives, check the room fingerprint. Only rooms
                //    that survive fetch their drawers via `drawers_in_wing_room`.
                // 4. Apply `prefix(scan_bound)` after collection so this path
                //    emits at most `scan_bound` rows.
                //
                // `drawers_in_wing_room` already excludes tombstoned rows, so no
                // post-filter is needed.
                //
                // Note on hydration: `drawers_in_wing_room` always loads full rows
                // (content included). For .structured and .bitmapOnly callers the
                // blob is loaded unnecessarily, but the pruning path visits only
                // surviving rooms — typically a small fraction of the estate — so
                // the dominant cost is the SQL scan, not the blob transfer.
                // Room-fingerprint enumeration. A failure here means the pruning
                // path cannot decide which rooms survive — surface it as a named
                // stage rather than silently scanning nothing.
                let entries = if force_room_fingerprints {
                    degraded_stages.push(recall_stage::ROOM_FINGERPRINTS_READ_FAILED.to_string());
                    Vec::new()
                } else {
                    match self.room_level_fingerprints() {
                        Ok(e) => e,
                        Err(_) => {
                            degraded_stages
                                .push(recall_stage::ROOM_FINGERPRINTS_READ_FAILED.to_string());
                            Vec::new()
                        }
                    }
                };

                // Cache wing-level survive decisions so each wing is checked once.
                // Keyed by wing name; value is true if the wing rollup survives.
                let mut wing_survives: std::collections::HashMap<String, bool> =
                    std::collections::HashMap::new();

                let mut rows: Vec<Drawer> = Vec::new();
                for entry in &entries {
                    // Wing-level pre-check: fetch the wing rollup (room == "")
                    // and test it. Cache the decision to avoid re-querying for
                    // subsequent rooms in the same wing.
                    let wing_ok = wing_survives
                        .entry(entry.wing.clone())
                        .or_insert_with(|| {
                            // get() returns None when no wing rollup row exists
                            // yet (possible on an estate that never called
                            // or_in/rebuild). None → treat as surviving (sound:
                            // absent aggregate must not prune, per spec § 11.5).
                            match self.pruning_container_fingerprint(
                                &entry.wing,
                                crate::container_fingerprint_store::ContainerFingerprintStore::WING_ROLLUP_ROOM,
                            ) {
                                Ok(Some(fp)) => BitmapEvaluator::container_survives(
                                    &frame.filter_chain,
                                    fp,
                                ),
                                _ => true,
                            }
                        });
                    if !*wing_ok {
                        continue;
                    }
                    // Room-level check.
                    if !BitmapEvaluator::container_survives(&frame.filter_chain, entry.fingerprint)
                    {
                        continue;
                    }
                    // Surviving room: fetch its non-tombstoned drawers. A failure
                    // here means a room that SHOULD contribute rows silently
                    // contributed none — surface it as a named stage instead of
                    // returning a short result that looks like a genuine match set.
                    let room_drawers = if force_room_drawer {
                        if !degraded_stages
                            .iter()
                            .any(|s| s == recall_stage::ROOM_DRAWER_READ_FAILED)
                        {
                            degraded_stages
                                .push(recall_stage::ROOM_DRAWER_READ_FAILED.to_string());
                        }
                        Vec::new()
                    } else {
                        match self.store.drawers_in_wing_room(&entry.wing, &entry.room) {
                            Ok(d) => d,
                            Err(_) => {
                                if !degraded_stages
                                    .iter()
                                    .any(|s| s == recall_stage::ROOM_DRAWER_READ_FAILED)
                                {
                                    degraded_stages.push(
                                        recall_stage::ROOM_DRAWER_READ_FAILED.to_string(),
                                    );
                                }
                                Vec::new()
                            }
                        }
                    };
                    rows.extend(room_drawers);
                }
                // Apply bound after collection: this path emits at most scan_bound rows.
                rows.into_iter().take(scan_bound).collect()
            } else {
                // No pruning possible: bounded corpus scan, newest first by
                // (eventTime DESC, content DESC, id DESC).
                // Projects bodies away when neither filtering nor returned rows
                // need them; the evaluator reads tied bodies for ordering only.
                // A scan failure is surfaced as the live-rows stage rather than
                // masquerading as a genuine-empty corpus.
                if force_live_rows {
                    degraded_stages.push(recall_stage::LIVE_ROWS_READ_FAILED.to_string());
                    Vec::new()
                } else {
                    // Use the DESC-ordered bounded scan so the cap selects
                    // the NEWEST drawers by event time rather than the
                    // oldest. With ASC ordering and a 256-row cap, any drawer
                    // whose event time falls after the 256th-oldest would be
                    // invisible to Director-style callers. DESC ordering
                    // makes the cap window cover the most recent content.
                    // The bound counts ADMISSIBLE rows (spec B-11): the newest
                    // window is evaluated against the chain, and while it holds
                    // fewer than `scan_bound` admissible rows and the store had
                    // more to give, the window doubles and is read again. A
                    // frame most rows satisfy settles on the first window; a
                    // frame few rows satisfy (a time window, a lineage, a
                    // room, a lattice anchor) walks back until it has its
                    // newest `scan_bound` matches or the estate is exhausted —
                    // never "the matches among the newest 256".
                    let mut window = scan_bound;
                    loop {
                        let scanned = if needs_content_for_filter || caller_needs_blob {
                            self.store.all_drawers_bounded_desc(Some(window))
                        } else {
                            self.store.all_drawers_bounded_projected_desc(Some(window))
                        };
                        let rows = match scanned {
                            Ok(rows) => rows,
                            Err(_) => {
                                degraded_stages.push(recall_stage::LIVE_ROWS_READ_FAILED.to_string());
                                break Vec::new();
                            }
                        };
                        let exhausted = rows.len() < window;
                        let live: Vec<Drawer> =
                            rows.into_iter().filter(|d| d.tombstoned_at.is_none()).collect();
                        if exhausted {
                            break live;
                        }
                        let admitted = BitmapEvaluator::admitted_count(
                            &frame, &live, self.store.as_ref(), &self.resolve_node_names_for_drawers(&live))
                            .unwrap_or(live.len());
                        if admitted >= scan_bound {
                            break live;
                        }
                        window = window.saturating_mul(2);
                    }
                }
            };

        // Hint memories (seeded at provision in AI_Charter_Hint room) are normal
        // drawers — embedded and recallable like any other drawer. No filter here.

        // Run the four-tier bitmap evaluator pipeline. A failure is SURFACED as
        // a named degraded stage rather than masquerading as a genuine-empty
        // result — recall is non-throwing per spec § 7.8.1, so the stream's
        // degraded_stages is the channel. Skipped when an upstream read already
        // failed (candidates is empty for a named reason; re-evaluating would
        // only re-confirm empty).
        let mut withheld_by_sensitivity = 0;
        let filtered: Vec<Drawer> = if !degraded_stages.is_empty() {
            Vec::new()
        } else if force_bitmap_eval {
            degraded_stages.push(recall_stage::BITMAP_EVAL_FAILED.to_string());
            Vec::new()
        } else {
            match BitmapEvaluator::evaluate_result(&frame, &candidates, self.store.as_ref(), &self.resolve_node_names_for_drawers(&candidates)) {
                Ok(evaluation) => {
                    withheld_by_sensitivity = evaluation.withheld_by_sensitivity;
                    evaluation.rows
                },
                Err(_) => {
                    degraded_stages.push(recall_stage::BITMAP_EVAL_FAILED.to_string());
                    Vec::new()
                }
            }
        };

        // Opt-in trace writes: `None` writes nothing; `Some(n)` writes at most
        // the first min(n, filtered.len()) surfaced rows. The reward sweep cares
        // only about what was returned to the caller. `recalled_at` is stored as
        // TEXT ISO8601 per the fleet date rule.
        //
        // FAIL-CLOSED: a trace-write fault does NOT empty the result — recall
        // stays non-throwing and the caller still receives its rows. But a
        // DROPPED trace is the reward sweep's missing input, so it is SURFACED as
        // `recall.trace_write_failed` on the same degraded_stages channel the
        // internal-read failures use, rather than silently swallowed. Genuine
        // success records nothing.
        if let Some(trace_limit) = frame.trace_limit {
            let count = trace_limit.min(filtered.len());
            if count > 0 {
                let recalled_at = format_iso8601(now);
                let traces: Vec<RecallTraceItem> = filtered[..count]
                    .iter()
                    .map(|drawer| {
                        RecallTraceItem::new(
                            Uuid::new_v4().to_string(),
                            drawer.id.clone(),
                            recalled_at.clone(),
                            None, // LocusKit has no scoring signal, so recall rows carry no score
                            0,    // operational_bitmap = 0 (used = false)
                        )
                    })
                    .collect();
                // TEST-ONLY seam: a forced `.traceWrite` drives this write to
                // fail without a genuinely-broken store. No production caller
                // arms it; in a production build `force_trace_write` is `false`
                // and the branch is optimised away.
                let write_result = if force_trace_write {
                    Err(LocusKitError::SqliteError(
                        "forced trace-write fault (test seam)".to_string(),
                    ))
                } else {
                    self.store.insert_recall_traces(&traces, now)
                };
                if write_result.is_err() {
                    degraded_stages.push(recall_stage::TRACE_WRITE_FAILED.to_string());
                }
            }
        }

        let page_size = frame.limit.unwrap_or(RecallStream::DEFAULT_PAGE_SIZE);
        RecallStream::new(filtered, page_size, frame.hydration_level)
            .with_degraded_stages(degraded_stages)
            .with_withheld_by_sensitivity(withheld_by_sensitivity)
    }
}
