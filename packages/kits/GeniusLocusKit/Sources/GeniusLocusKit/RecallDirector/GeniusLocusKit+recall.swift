// Over 150 lines: recall(_:_:now:) is one function; splitting its body would be a logic change.
import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    // MARK: - Primary entry point

    /// Route a `GLKRecallRequest` through the Recall Director.
    ///
    /// The director:
    /// 1. Resolves the estate for `handle` (throws `estateNotOpen` if stale).
    /// 2. Computes a `RecallPlan` — effective mode and frontier-K.
    /// 3. Dispatches to the lane named in `request.mode`.
    /// 4. Returns a `GLKRecallResult` carrying the plan, hits, and provenance.
    /// 5. If the handle is non-frozen and `request.origin == .external`, queues the
    ///    surfaced hits' reward-trace rows as one job on the estate's
    ///    "recall-trace" stream before replying (GENIUSLOCUSKIT_SPEC "Reward
    ///    traces leave the reply path"); the background writer and the readers'
    ///    drain move them into `recall_trace`. A failed trace enqueue is the
    ///    `recall.trace_write_failed` degraded stage; the hits are unchanged.
    ///    When the result also has ≥ 2 distinct drawer ids it enqueues a dreaming
    ///    item onto the "dreaming" stream (recall-driven dreaming, spec §12.2),
    ///    whose failure is only logged. Only external-origin scored recall
    ///    queues either job (B-10a): internal reads (dreaming, signals, recipes,
    ///    migration, benchmarks) never enqueue.
    ///
    /// - Parameters:
    ///   - handle: The estate to recall from. Must be open in this kit.
    ///   - request: The fully-specified recall request.
    ///   - now: The caller's instant (GENIUSLOCUSKIT_SPEC I-8). The idle
    ///     cross-encoder release, the lanes, the trace rows' `recalledAt` and
    ///     both enqueues all run at it.
    /// - Returns: A `GLKRecallResult` with hits ordered as the active lane produced them.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func recall(
        _ handle: EstateHandle, _ request: GLKRecallRequest, now: Date
    ) async throws -> GLKRecallResult {
        // Gate quiesced/draining estates before any plan work. The requireMounted
        // check is the same gate wired to the write verbs in Verbs/ — recall
        // is included here because AriaMcpKit can call this method directly with a
        // GLKRecallRequest, bypassing the RecallFrame overload in GeniusLocusKit+recallVerb.swift.
        try requireMounted(handle, verb: "recall")
        // The call's one instant is the caller's `now` (GENIUSLOCUSKIT_SPEC
        // I-8): the fetch cache's window, the trace rows, the lanes' metric
        // stamps and LocusKit's recall all read it.
        // Give back a cross encoder that has sat idle past the idle time
        // before this recall (the lifecycle reads no clock of its own).
        releaseIdleCrossEncoders(now: now)
        // Resolve the estate up front. A stale handle surfaces here as
        // estateNotOpen before any plan work.
        let estate = try estate(for: handle)
        // Compute the execution plan. frontierK bounds candidate retrieval:
        // min(max(limit * 4, 64), 256) ensures we pull enough candidates
        // for scoring without retrieving unbounded rows.
        //
        // Three-level precedence (highest to lowest):
        //   1. request.frontierK — a per-call override the caller sets directly
        //      on the request, clamped to [frontierKFloor, frontierKCeiling].
        //   2. recallShape.frontierK — the shape-level pool override from the
        //      signed-weight steering vector, also clamped.
        //   3. Engine formula — the computed default above, which scales with
        //      the request's limit so larger result sets get a deeper frontier.
        //
        // Neither the per-call nor the shape override can exceed [64, 256], so
        // no caller can request an unbounded scan.
        let computedFrontierK = min(max(request.limit.saturatingMultiplied(by: 4), 64), 256)
        let frontierK: Int
        if let requestOverride = request.frontierK {
            // Per-call override wins; clamp to the same envelope the engine uses.
            frontierK = min(RecallShape.frontierKCeiling, max(RecallShape.frontierKFloor, requestOverride))
        } else {
            // Shape override (if any), then engine default.
            frontierK = request.recallShape?.effectiveFrontierK(engineDefault: computedFrontierK)
                ?? computedFrontierK
        }
        let plan = RecallPlan(
            effectiveMode: request.mode,
            frontierK: frontierK,
            weights: .uniform
        )
        GLKLog.kit.debug(
            "RecallDirector: mode=\(request.mode.rawValue, privacy: .public) limit=\(request.limit, privacy: .public) frontierK=\(frontierK, privacy: .public)"
        )

        // Recall router: consult the route list before reading the directive.
        // The director resolves each route's estate preference here (the
        // router itself never touches the estate), then the router walks
        // `recallRoutes` against the question's content shape and returns
        // either the original request or a transformed one (with a directive
        // applied). A request that already carries a directive is never
        // re-routed (the strict-transcript operation keeps its own directive).
        let routePreferences = await provisionedRecallRoutePreferences(for: handle)
        let (routedRequest, firedRouteKey) = applyRecallRoutes(
            request, preferences: routePreferences)

        // Cross-encoder stage (CrossEncoderStage): resolve the directive
        // before the lanes run so the lanes' presentation cut can be widened
        // to the stage's pool. The plan (frontierK) above is computed from the
        // caller's limit and is unchanged, so the candidate pool the lanes
        // score is identical with or without a directive; only the cut is
        // wider, and the caller's limit is re-applied after the stage. A nil
        // or bypass directive leaves `laneRequest` equal to `routedRequest`.
        let directive = routedRequest.rerankDirective
        // The server's recall effort and candidate pick, read once so one
        // recall runs under one value (RecallSettings.swift).
        let recallSettings = recallSettingsState
        var crossEncoderLimits: CrossEncoderLimits? = nil
        // Whether the limits came from the recall effort setting (an apply on
        // a packaged profile, not strict transcript): the report then
        // records the level and the pick.
        var limitsFromSetting = false
        var laneRequest = routedRequest
        if let directive, directive.action == .apply,
           let profile = Self.packagedCrossEncoderProfiles[directive.profileID] {
            // Strict transcript recall uses the frozen product recipe. A
            // lowered manifest limit would otherwise apply its classifier to
            // only part of the required head.
            let strict = directive.requirement == .strictTranscript
            let limits = strict
                ? CrossEncoderLimits(profile: .minilmL6)
                : await provisionedCrossEncoderLimits(
                    profile: profile, effort: recallSettings.effectiveEffort, for: handle)
            limitsFromSetting = !strict
            crossEncoderLimits = limits
            if routedRequest.limit < limits.pool {
                laneRequest = routedRequest.replacing(limit: limits.pool)
            }
        }

        // `laneResult` holds the raw per-lane output before the admission gate.
        let laneResult: GLKRecallResult
        switch request.mode {
        case .locusOnly:
            laneResult = try await recallLocusOnly(
                estate: estate, request: laneRequest, plan: plan, handle: handle, now: now)

        case .corpusOnly:
            laneResult = try await recallCorpusOnly(
                estate: estate, request: laneRequest, plan: plan, handle: handle, now: now)

        case .hybrid:
            laneResult = try await recallHybrid(
                estate: estate, request: laneRequest, plan: plan, handle: handle, now: now)

        case .unionBest:
            laneResult = try await recallUnionBest(
                estate: estate, request: laneRequest, plan: plan, handle: handle,
                crossLimits: crossEncoderLimits, recallSettings: recallSettings, now: now)

        case .nodeTreeNative:
            // The nodeTreeNative mode injects host-tree topology edges into the
            // StructureGraph via recallTunnels (the structural lens path), not via
            // the scored drawer-recall path. For drawer retrieval, this mode
            // delegates to the locusOnly bitmap lane so all estate drawers are
            // reachable through the normal bitmap filter. The tree-edge union
            // happens separately when the structural lenses call recallTunnels:
            // GLK freezes the provider's treeEdges(scope:nil) result exactly once
            // at that call (G1) and appends synthetic containment tunnels to the
            // estate's stored tunnels before returning the union.
            //
            // nodeTreeNative routes to locusOnly; no corpus/vector stages are
            // attempted, so its only degradations are the locusOnly drain's.
            laneResult = try await recallLocusOnly(
                estate: estate, request: laneRequest, plan: plan, handle: handle, now: now)
        }

        // §11.18 anomalous-flag admission gate — applied BEFORE scoring writes
        // and dreaming enqueue so trace rows and the dreaming pipeline only see
        // the candidates the caller actually receives.
        //
        // nil  = no filtering (byte-identical to a request without this param).
        // true = admit ONLY anomalous drawers (bit 26 set).
        // false = EXCLUDE anomalous drawers (bit 26 clear).
        //
        // Hits without a hydrated drawer (drawer == nil) are always admitted
        // unchanged — the isAnomalous bit requires a hydrated body to test.
        // laneRanks is preserved verbatim so trace-row attribution remains
        // correct for the ids that survive the gate.
        let admitted: GLKRecallResult
        if let anomalousFilter = request.anomalousFilter {
            let admissible = laneResult.hits.filter { hit in
                // Unhydrated hits carry no drawer body; admit them to avoid
                // silently dropping results from non-full hydration recall.
                guard let drawer = hit.drawer else { return true }
                return drawer.isAnomalous == anomalousFilter
            }
            admitted = laneResult.replacing(hits: admissible)
        } else {
            // No filter — pass through byte-identical.
            admitted = laneResult
        }

        // The cross column was scored inside the unionBest lane (step 5.95)
        // and, under a directive of `apply`, ranked by the Ranker's
        // `crossRerank` formula there; the lane's result carries the report
        // and any degraded stage. Nothing reorders after the admission gate.
        // The caller's limit is re-applied ONLY when the lanes were widened to
        // the pool: an unwidened lane result keeps its own cut (unionBest may
        // return a tie-widened page), exactly as it does without a directive.
        // A directive on a lane other than unionBest (the hybrid and
        // corpus-only lanes score no cross column) is reported degraded with
        // `lane_unsupported`, and the incoming order stands.
        let result: GLKRecallResult
        if let directive {
            let widened = laneRequest.limit != routedRequest.limit
            var report: CrossEncoderReport? = admitted.crossEncoder ?? (
                directive.action == .apply
                    ? .degraded(directive, reason: CrossEncoderStage.Reason.laneUnsupported, limits: crossEncoderLimits)
                    : .bypassed(directive))
            if limitsFromSetting, let ran = report, ran.status != .bypassed {
                report = ran.with(effort: recallSettings.effectiveEffort, candidatePick: recallSettings.effectivePick)
            }
            let laneDegraded = admitted.crossEncoder == nil && directive.action == .apply
            // Store the original caller `request` in the result — `result.request`
            // is the caller's request as submitted. The route and cross-encoder
            // fields communicate what the director did on top of it.
            result = admitted.replacing(
                request: request,
                hits: widened ? Array(admitted.hits.prefix(max(0, routedRequest.limit))) : admitted.hits,
                degradedStages: laneDegraded
                    ? admitted.degradedStages + [CrossEncoderStage.degradedStage] : nil,
                crossEncoder: .some(report))
        } else {
            result = admitted
        }

        // Queue traces and the dreaming item only for non-frozen external-origin
        // scored recalls. Frozen reads skip both side effects without changing
        // hits, route or degraded stages. Internal reads never enqueue: doing so
        // would feed dreaming, signals and recipes back into the dreaming pipeline.
        //
        // The dreaming enqueue also requires ≥ 2 distinct surfaced drawer ids;
        // one drawer makes no co-recall pair for the REM-ALPHA drainer. Its
        // outcome is logged inside `enqueueDreamingItem` and not reported.
        // Both jobs carry the caller's instant, `now`.
        var finalResult = result
        // Inject the fired route key so callers can see which route, if any,
        // transformed this request. nil when no route fired (the common case).
        if let key = firedRouteKey {
            finalResult = finalResult.replacing(route: key)
        }
        if request.origin == .external, !matrixFrozenHandles.contains(handle) {
            // Reward-cycle trace rows: cover the hits the caller receives,
            // with door/composition/laneRanks attribution. traceLimit caps the
            // rows to the caller's limit when a recipe passes a coarse pool.
            // They are queued, not written, so the reply never waits on the
            // estate's transaction gate. A failed enqueue is non-fatal:
            // surfaced on degradedStages as "recall.trace_write_failed".
            let budget = request.traceLimit ?? request.limit
            let surfaced = finalResult.hits.prefix(max(0, budget))
            if !surfaced.isEmpty {
                let composition = request.composition
                    ?? "\(request.mode.rawValue)/\(request.scoring.rawValue)"
                let items = surfaced.map { hit in
                    RecallTraceItem(
                        target: hit.id,
                        recalledAt: now,
                        score: Double(hit.score.final),
                        operationalBitmap: 0,
                        door: request.door,
                        composition: composition,
                        laneRanks: RecallTraceItem.packLaneRanks(finalResult.laneRanks[hit.id] ?? [:]))
                }
                if await enqueueRecallTraceJob(items: Array(items), handle: handle, now: now) == .failed {
                    finalResult = finalResult.replacing(
                        degradedStages: finalResult.degradedStages + ["recall.trace_write_failed"])
                }
            }

            _ = await enqueueDreamingItem(drawers: finalResult.drawers, handle: handle, now: now)
        }

        return finalResult
    }
}
