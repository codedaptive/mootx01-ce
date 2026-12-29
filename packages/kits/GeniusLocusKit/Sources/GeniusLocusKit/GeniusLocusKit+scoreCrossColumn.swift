// GeniusLocusKit+scoreCrossColumn.swift — GeniusLocusKit
//
// Over 150 lines: scoreCrossColumnHolding(...) is one function; splitting its body would be a logic change.
//
// The cross-encoder stage as the director runs it (the stage's surface: GeniusLocusKit+CrossEncoderLimits.swift).

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit

// MARK: - The stage as the director runs it

extension GeniusLocusKit {

    /// Score the `cross` column: the MiniLM pair classifier's best logit for
    /// each of the first `limits.head` candidates of the pool (the first
    /// `limits.pool` of `candidates`, in the order the director proposes
    /// them). The column is atomic (ruling 2026-09-29): nothing here reorders
    /// or fuses; the Ranker's `crossRerank` formula ranks by it when the
    /// directive applies, and every logit is logged.
    ///
    /// `candidates` carry hydrated drawers (content, provenance) so the
    /// strict transcript path can admit only eligible transcript rows and
    /// the non-strict path can cut spans from the content. The returned
    /// `eligible` set (strict only) names the rows the strict recipe admits;
    /// the director returns no other row under a strict directive. A degraded
    /// stage returns no logits and its reason on the report; a strict directive
    /// also records its `StrictTranscriptRerankOutcome` there. `lane` is `.bulk`
    /// for the developer signal log's whole-pool scoring
    /// (`encoder.bulk_compute_unit`) and `.recall` for the applied rerank.
    func scoreCrossColumn(
        handle: EstateHandle,
        request: GLKRecallRequest,
        directive: RerankDirective,
        profile: CrossEncoderProfile?,
        limits: CrossEncoderLimits?,
        candidates: [RecallHit],
        now: Date,
        lane: EncoderLane = .recall
    ) async -> (logits: [String: Float], eligible: Set<String>?, report: CrossEncoderReport, degraded: Bool) {
        // The scorer is held from the lane's hand-out until this stage
        // returns, so an idle release never takes it mid-query.
        let use = CrossEncoderUse()
        let result = await scoreCrossColumnHolding(
            use, handle: handle, request: request, directive: directive,
            profile: profile, limits: limits, candidates: candidates, now: now, lane: lane)
        if use.held { endCrossEncoderUse(for: handle) }
        return result
    }

    /// The stage body of `scoreCrossColumn`; marks `use` once the lane has
    /// handed it the lifecycle's scorer (the bulk lane's own scorer takes no hold).
    private func scoreCrossColumnHolding(
        _ use: CrossEncoderUse,
        handle: EstateHandle,
        request: GLKRecallRequest,
        directive: RerankDirective,
        profile: CrossEncoderProfile?,
        limits: CrossEncoderLimits?,
        candidates: [RecallHit],
        now: Date,
        lane: EncoderLane
    ) async -> (logits: [String: Float], eligible: Set<String>?, report: CrossEncoderReport, degraded: Bool) {
        let strict = directive.requirement == .strictTranscript
        var strictEligibleIDs: Set<String>?
        func unavailable(
            _ reason: StrictTranscriptRerankOutcome.Reason,
            record: EncoderModelRow? = nil,
            queryDimension: Int? = nil,
            fresh: Int = 0,
            scored: Int = 0
        ) -> (logits: [String: Float], eligible: Set<String>?, report: CrossEncoderReport, degraded: Bool) {
            let outcome = StrictTranscriptRerankOutcome(
                status: .unavailable, reason: reason, encoderModelID: record?.modelID,
                encoderModelVersion: record?.modelVersion, queryDimension: queryDimension,
                freshHeadCandidates: fresh, scoredHeadCandidates: scored)
            return ([:], strictEligibleIDs, .degraded(
                directive, reason: reason.rawValue, limits: limits, strictTranscript: outcome), true)
        }
        guard directive.action == .apply else {
            return ([:], nil, .bypassed(directive), false)
        }
        guard let profile, let limits else {
            return strict
                ? unavailable(.profileMismatch)
                : ([:], nil, .degraded(directive, reason: CrossEncoderStage.Reason.profileUnknown, limits: nil), true)
        }
        let rawQuery = request.queryText ?? ""
        let query = rawQuery.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !query.isEmpty else {
            return strict
                ? unavailable(.invalidQueryVector)
                : ([:], nil, .degraded(directive, reason: CrossEncoderStage.Reason.noQueryText, limits: limits), true)
        }

        let requestedPool = min(limits.pool, candidates.count)
        let strictPool = strict
            ? CrossEncoderStage.strictTranscriptPool(Array(candidates.prefix(requestedPool)))
            : Array(candidates.prefix(requestedPool))
        strictEligibleIDs = strict ? Set(strictPool.map(\.id)) : nil
        if strict, strictPool.isEmpty {
            return unavailable(.ineligibleTranscript)
        }
        let pool = strictPool.count
        let head = min(limits.head, pool)
        let headHits = Array(strictPool.prefix(head))

        var strictRecord: EncoderModelRow?
        var strictQuery: [Float]?
        var strictRows: [String: [SpanRerankVector]] = [:]
        var strictSnapshot: StrictSynapseSpanRerankSnapshot?
        if strict {
            guard profile == .minilmL6,
                  CrossEncoderProfile.minilmL6Revision == "233902d25c440f23af6f7d6e94d2946bac0bee0a",
                  limits == CrossEncoderLimits(profile: .minilmL6) else {
                return unavailable(.profileMismatch)
            }
            guard let record = try? await activeEncoderModelRecord(for: handle) else {
                return unavailable(.activeEncoderUnavailable)
            }
            guard record == Self.defaultEncoderModelRow(isActive: true),
                  let encoder = spanEncoders[handle],
                  encoder.spec == EncoderModelSpec(row: record) else {
                return unavailable(.activeEncoderMismatch, record: record)
            }
            guard let source = spanRerankSources[handle],
                  source.encoder.modelID == record.modelID,
                  let strictSource = source.store as? SynapseSpanVectorReader else {
                return unavailable(.spanSourceUnavailable, record: record)
            }
            strictRecord = record
            do {
                let vector = try await source.encoder.encodeQuery(rawQuery)
                guard vector.count == EncoderModelSeed.dim, vector.allSatisfy(\.isFinite) else {
                    return unavailable(.invalidQueryVector, record: record, queryDimension: vector.count)
                }
                strictQuery = vector
                let snapshot = try await strictSource.strictSpanVectorSnapshot(
                    itemIDs: headHits.map(\.id), modelID: record.modelID)
                guard snapshot.malformedRows.isEmpty else {
                    return unavailable(.spansStaleOrMalformed, record: record,
                                       queryDimension: vector.count)
                }
                strictSnapshot = snapshot
                strictRows = snapshot.rows
            } catch {
                return unavailable(.spansUnavailable, record: record)
            }
            guard let after = try? await activeEncoderModelRecord(for: handle), after == record,
                  spanEncoders[handle]?.spec == EncoderModelSpec(row: record),
                  spanRerankSources[handle]?.encoder.modelID == record.modelID,
                  let snapshot = strictSnapshot,
                  (try? await strictSource.revalidatesStrictSpanVectorSnapshot(snapshot)) == true else {
                return unavailable(.servingStateChanged, record: record,
                                   queryDimension: strictQuery?.count)
            }
        }

        let scorer: any PairScorer
        let coldLoad: Bool
        // The lifecycle's scorer serves the recall lane, and the bulk lane
        // while both lanes name one compute unit; only that scorer is held.
        let holdsLifecycleScorer = lane == .recall || encoderComputeUnits.sharesOneEncoder
        switch await pairScorer(profile: profile, for: handle, now: now, holding: holdsLifecycleScorer, lane: lane) {
        case .loaded(let value, let cold):
            use.held = holdsLifecycleScorer
            scorer = value
            coldLoad = cold
        case .unavailable(let reason):
            return strict
                ? unavailable(.scorerUnavailable, record: strictRecord,
                              queryDimension: strictQuery?.count)
                : ([:], nil, .degraded(directive, reason: reason, limits: limits), true)
        }

        // ContinuousClock reads here are telemetry only (stageMillis); they never
        // feed the hit order or the scores. This is the same pattern as QueueKit's
        // drain loop, which also reads ContinuousClock inside its header without
        // violating the engine-determinism rule.
        let clock = ContinuousClock()
        let started = clock.now

        // Span rows and the query vector come from the registered span rerank
        // source when there is one; a read failure only means the windowed
        // fallback in `selectSpans` is used, never a degrade.
        var rows: [String: [SpanRerankVector]] = [:]
        var queryVector: [Float]? = nil
        if !strict, let source = spanRerankSources[handle], !headHits.isEmpty,
           let vector = try? await source.encoder.encodeQuery(query), !vector.isEmpty {
            queryVector = vector
            // The head is the top of the pool (recallUnionBest's candidates, built from
            // lanes that already drop CorpusKit tombstones), so no tombstoned id is read here.
            rows = (try? await source.store.spanVectors(
                itemIDs: headHits.map(\.id), modelID: source.encoder.modelID)) ?? [:]
        }
        let spec = strictRecord.map { EncoderModelSpec(row: $0) }
            ?? spanEncoders[handle]?.spec ?? EncoderModelSpec.floor

        // The column: each scored candidate's best logit over its spans.
        // The rerank lane: a scorer that asked for the Neural Engine and is on
        // a fallback tries the engine again before it scores (a no-op on the
        // engine or for a scorer an operator put on the GPU or the CPU, and at
        // most once a minute off it).
        await scorer.reattemptEngine()
        var logits: [String: Float] = [:]
        var fresh = 0
        var scored = 0
        for hit in headHits {
            guard let content = hit.drawer?.content else { continue }
            let spans: [String]
            if strict {
                let expectedVersion = SpanContentVersion.fnv1a64(content)
                let wordCount = Spanner.words(content).count
                guard let rows = strictRows[hit.id], !rows.isEmpty,
                      rows.allSatisfy({ row in
                          row.contentVersion == expectedVersion && row.int8.count == EncoderModelSeed.dim &&
                          row.scale.isFinite && row.scale > 0 && row.startWord >= 0 &&
                          row.endWord > row.startWord && row.endWord <= wordCount
                      }), let strictQuery else {
                    return unavailable(.spansStaleOrMalformed, record: strictRecord,
                                       queryDimension: strictQuery?.count, fresh: fresh, scored: scored)
                }
                fresh += 1
                spans = CrossEncoderStage.selectSpans(
                    content: content, rows: rows, queryVector: strictQuery,
                    limit: limits.spans, windowWords: spec.windowWords,
                    overlapDivisor: spec.overlapDivisor)
                guard !spans.isEmpty,
                      (rows.count < limits.spans || spans.count == limits.spans) else {
                    return unavailable(.spansUnavailable, record: strictRecord,
                                       queryDimension: strictQuery.count, fresh: fresh, scored: scored)
                }
            } else {
                spans = CrossEncoderStage.selectSpans(
                    content: content, rows: rows[hit.id], queryVector: queryVector,
                    limit: limits.spans, windowWords: spec.windowWords,
                    overlapDivisor: spec.overlapDivisor)
            }
            guard !spans.isEmpty else { continue }
            do {
                let values = try await scorer.score(query: strict ? rawQuery : query, spans: spans)
                if let best = values.max() {
                    logits[hit.id] = best
                    scored += 1
                }
            } catch {
                GLKLog.kit.error(
                    "cross encoder: scoring failed (\(String(describing: error), privacy: .public)); the cross column stays unscored (estate: \(handle.estateUUID, privacy: .public))"
                )
                return strict
                    ? unavailable(.scorerFailed, record: strictRecord,
                                  queryDimension: strictQuery?.count, fresh: fresh, scored: scored)
                    : ([:], nil, .degraded(directive, reason: CrossEncoderStage.Reason.scorerFailed, limits: limits), true)
            }
        }
        if strict {
            guard let record = strictRecord,
                  let after = try? await activeEncoderModelRecord(for: handle), after == record,
                  spanEncoders[handle]?.spec == EncoderModelSpec(row: record),
                  spanRerankSources[handle]?.encoder.modelID == record.modelID,
                  let source = spanRerankSources[handle],
                  let strictSource = source.store as? SynapseSpanVectorReader,
                  let snapshot = strictSnapshot,
                  (try? await strictSource.revalidatesStrictSpanVectorSnapshot(snapshot)) == true else {
                return unavailable(.servingStateChanged, record: strictRecord,
                                   queryDimension: strictQuery?.count, fresh: fresh, scored: scored)
            }
            guard scored == headHits.count else {
                return unavailable(.spansUnavailable, record: record,
                                   queryDimension: strictQuery?.count, fresh: fresh, scored: scored)
            }
        }
        let elapsed = clock.now - started
        let report = CrossEncoderReport(
            status: .applied, requested: true, reason: directive.reason,
            profileID: directive.profileID, modelVersion: profile.modelVersion,
            backend: scorer.backend, pool: pool, head: head, spans: limits.spans,
            scored: scored, coldLoad: coldLoad,
            stageMillis: Int(elapsed / .milliseconds(1)),
            strictTranscript: strict ? StrictTranscriptRerankOutcome(
                status: .applied, reason: nil, encoderModelID: strictRecord?.modelID,
                encoderModelVersion: strictRecord?.modelVersion,
                queryDimension: strictQuery?.count, freshHeadCandidates: fresh,
                scoredHeadCandidates: scored,
                classifierProfileID: profile.modelID,
                classifierModelRevision: CrossEncoderProfile.minilmL6Revision,
                validatedPoolLimit: limits.pool, validatedHeadLimit: limits.head,
                validatedSpansLimit: limits.spans, validatedRRFK: profile.rrfK,
                servingGeneration: strictSnapshot?.servingGeneration,
                freshnessVerified: fresh == headHits.count) : nil)
        return (logits, strictEligibleIDs, report, false)
    }
}
