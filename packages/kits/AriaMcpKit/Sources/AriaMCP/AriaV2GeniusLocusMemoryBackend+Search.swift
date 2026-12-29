// The GeniusLocusKit memory backend's search (`moot_memory_search`).
// Over the 150-line limit: `search(_:context:)` is one function body of
// about 200 lines that cannot be split without a logic edit, so it stays whole.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire

extension AriaV2GeniusLocusMemoryBackend {
    public func search(_ request: AriaV2MemorySearchRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2SearchResult {
        try validateEstate(request.estateID, context: context)
        // The request instant, read once: both recall passes and the synthesis run at it.
        let now = context.now()
        // For near: queries, store the anchor UUID so it can be excluded from the
        // hit list before it reaches the packager. The anchor self-matches as rank-0
        // and would corrupt the m1 (margin) signal if included.
        let anchorID: UUID? = request.near
        let query: String
        if let requestQuery = request.query {
            query = requestQuery
        } else if let near = request.near {
            // This is the BACKEND get, which MARKS each record with
            // `isAuthorized` (normal or elevated under the fail-closed
            // provenance decode) but does not filter — the filtering lives
            // one layer up in AriaV2MemoryOperations. Taking
            // `.first` here would use the content of a row the caller may not
            // read, and pivoting through a gated anchor leaks its
            // content-derived neighbours past the redaction boundary. So the
            // verdict this read already computed is applied here rather than
            // discarded.
            //
            // An unauthorized anchor and an absent one both yield an empty
            // result: the caller must not be able to tell which, which is the
            // same oracle-free shape memory_get uses.
            let source = try await get(AriaV2MemoryGetRequest(memoryIDs: [near], depth: .full, estateID: request.estateID), context: context)
            guard let anchor = source.first(where: \.isAuthorized) else {
                return AriaV2SearchResult(records: [], answerBlock: nil, totalCount: 0)
            }
            query = anchor.content
        } else {
            return AriaV2SearchResult(records: [], answerBlock: nil, totalCount: 0)
        }
        // Build filter chain: sensitivity ceiling first (always present), then
        // caller's filter/wing/media_type arguments in composition order.
        // The sensitivity ceiling suppresses the BitmapEvaluator default narrower
        // ceiling (.elevated), matching the precedence documented in ToolDispatch.
        var filterChain: [Filter] = [.sensitivityAtMost(context.maximumSensitivity)]
        if context.exportableOnly { filterChain.append(.exportable) }
        // The call's start_date / end_date window: a frame
        // predicate before the fetch, never a score term.
        filterChain += try await AriaV2EventWindow.filters()
        if let filterStr = request.filter {
            switch filterStr {
            case "unconfirmed":   filterChain.append(.unconfirmed)
            case "userConfirmed": filterChain.append(.userConfirmed)
            case "exportable":    filterChain.append(.exportable)
            case "contained":     filterChain.append(.contained)
            // isPinned: container-fingerprint pruning path (Feature-flag adoption §1).
            case "pinned":        filterChain.append(.hasFeatureFlag(.isPinned))
            default: break // validated at decode; impossible at runtime
            }
        }
        // wing: scope recall to a named wing of the estate.
        if let wingName = request.wing {
            filterChain.append(.inWing(wingName))
        }
        // media_type: constrain recall to drawers with a specific media capture type.
        if let mediaType = request.mediaType {
            switch mediaType {
            case "voice": filterChain.append(.hasFeatureFlag(.hasVoice))
            case "image": filterChain.append(.hasFeatureFlag(.hasImage))
            default: break // validated at decode; impossible at runtime
            }
        }
        // Door/scoring precedence: explicit door > explicit scoring > A1 DoorManifest > matrixAware.
        // 'door=guess' reads the optimizer-provisioned per-corpus DoorManifest.
        // Direct door scoring rawValues bypass the A1 config.
        let scoring: GLKRecallScoring
        if let doorStr = request.door {
            switch doorStr {
            case "guess":
                // A1 per-corpus static config: read the DoorManifest provisioned by
                // the quality optimizer. Absent or malformed key falls back to .matrixAware.
                let doorManifest = try await kit.provisionedDoorConfig(for: handle)
                scoring = doorManifest.scoring
            default:
                // doorStr was validated at decode as a GLKRecallScoring rawValue.
                scoring = GLKRecallScoring(rawValue: doorStr) ?? .matrixAware
            }
        } else if let scoringStr = request.scoringKey {
            // scoringStr validated at decode; force-unwrap would be safe but use ?? for safety.
            scoring = GLKRecallScoring(rawValue: scoringStr) ?? .matrixAware
        } else {
            // Neither door nor scoring supplied: read the A1 per-corpus config.
            // Falls back to .matrixAware when no config is provisioned.
            let doorManifest = try await kit.provisionedDoorConfig(for: handle)
            scoring = doorManifest.scoring
        }
        // Decode ordering. 'byRelevanceDesc' maps to .byEventTimeDesc as a tie-break
        // within the scored layer; the final result order is driven by scores, not page order.
        let ordering: Ordering
        switch request.ordering {
        case "byEventTimeDesc": ordering = .byEventTimeDesc
        case "byEventTimeAsc":  ordering = .byEventTimeAsc
        case "byRoomAsc":         ordering = .byRoomAsc
        // byRelevanceDesc: results are relevance-ordered by the scoring machinery;
        // byEventTimeDesc serves as a stable tie-break within the scored layer.
        case "byRelevanceDesc":   ordering = .byEventTimeDesc
        default:                  ordering = .byEventTimeDesc // validated at decode; impossible
        }
        let recallPass: ([Filter]) async throws -> GLKRecallResult = { chain in try await kit.recall(handle, GLKRecallRequest(
            frame: RecallFrame(
                filterChain: chain,
                hydrationLevel: .full,
                limit: request.limit,
                ordering: ordering
            ),
            mode: .unionBest,
            scoring: scoring,
            limit: request.limit,
            fallback: .allowDegraded,
            queryText: query,
            origin: context.recallOrigin,
            // The Shape names the calculation: an explicit `formula` (with
            // its parameter overrides) selects the Ranker formula for this
            // call; absent, the estate manifest and then the scoring
            // strategy decide (no Shape is passed).
            recallShape: request.formula.map { RecallShape(formula: $0, formulaParameters: request.formulaParameters) },
            door: "memory_search",
            frontierK: request.frontierK.map { Int($0) },
            subSpanScoring: .off,
            // ADR-027 D3: the per-call `chest_diversity` modifier, nil when
            // the call carried none (the estate preference decides).
            chestDiversity: await AriaV2ChestDiversity.value
        ), now: now) }
        // `servedHits` excludes the near: anchor and provenance-restricted rows,
        // and under a live grant serves a restricted/secret drawer only after
        // its read-under-grant audit row is written. A rerun repeats this
        // recall with the failed ids excluded and replaces `result`.
        let anchorKey: String? = anchorID.map { LocusID.key($0.uuidString) }
        let served = try await servedHits(
            firstPass: try await recallPass(filterChain), anchorKey: anchorKey, context: context
        ) { excluded in
            // With `fallback: .allowDegraded` a rerun ranks differently if a lane degrades between passes.
            try await recallPass(filterChain + [.not(.idIn(excluded))])
        }
        let result = served.result
        let filteredHits = served.hits

        // answer:always|auto — compose an answer via GroundedSynthesis, then route
        // through GLKResultsPackager. answer:never is the fast path (no gate math).
        let composedAnswer: String?
        if request.answer != .never {
            // Under a live grant the synthesis reads only elevated-or-below
            // drawers and the restricted/secret ones whose audit row was written.
            let synthFrame = LocusKit.RecallFrame(
                filterChain: served.passedRestrictedIDs.map {
                    filterChain + [ReadUnderGrantAudit.synthesisFilter(passedRestrictedIDs: $0)]
                } ?? filterChain,
                hydrationLevel: .structured,
                limit: request.limit,
                ordering: ordering
            )
            let synthOut = try await GroundedSynthesis().run(
                input: .init(
                    frame: synthFrame,
                    now: now,
                    cueTerms: [],
                    cap: request.limit,
                    query: query,
                    excludeProvenanceSensitive: true
                ),
                estate: handle,
                kit: kit
            )
            composedAnswer = synthOut.context.summary
        } else {
            composedAnswer = nil
        }
        // Build the packager result on the anchor-excluded hit list so gate math
        // uses the same ranked set the caller sees. The tuning manifest supplies
        // thresholds; .default fills absent keys.
        let tuning = try await kit.provisionedRecallTuning(for: handle)
        // Always package the filtered list: the anchor exclusion and the
        // provenance exclusion above both have to reach the count.
        let packagerResult = result.replacing(hits: filteredHits)
        let packaged = GLKResultsPackager().package(
            result: packagerResult,
            mode: request.answer,
            composedAnswer: composedAnswer,
            thresholds: tuning.packagerThresholds
        )

        var records: [(record: AriaV2MemoryRecord, score: Double)] = []
        for hit in filteredHits {
            guard let drawer = hit.drawer else { continue }
            // Every remaining hit passed the provenance gate above.
            records.append((try await record(for: drawer, authorized: true), Double(hit.score.final)))
        }
        return AriaV2SearchResult(
            records: records,
            answerBlock: packaged.answerBlock,
            totalCount: packaged.totalCount,
            // Propagate the recall director's degraded stage names so the
            // operations layer can emit the "retrieval: degraded — <stage>…"
            // compact text control line naming what degraded.
            degradedStages: result.degradedStages,
            // The span rerank stage's registration, so discrimination can cap
            // a high verdict on a lexical-only ranking. Without this the
            // operations layer has no way to know the dense lane was dark.
            spanRerankRegistered: await kit.isSpanRerankRegistered(for: handle)
        )
    }
}
