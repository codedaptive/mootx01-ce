// Over 150 lines: querySignal(_:_:) is one function; splitting its body would be a logic change.

import CorpusKit
import CorpusKitWholeRecordDense
import Foundation
import LocusKit
import PersistenceKit
import SynapseKit

extension GeniusLocusKit {
    /// Query one explicitly registered RI representation directly. Provider selection occurs before any
    /// computation, and this path never enters fused recall, reranking or a
    /// model fallback. The estate's ordinary access/filter pipeline admits
    /// source IDs before the vector reader applies its candidate cap. Only rows
    /// covered by the actual current basis compete for that cap. Coverage stays
    /// incomplete because this reader does not attest whole-estate indexing.
    public func querySignal(_ handle: EstateHandle, _ request: SignalReadRequest) async throws
        -> SignalReadResult {
        try requireMounted(handle, verb: "querySignal")
        let estate = try estate(for: handle)
        guard request.mode == "only" else { throw SignalReadError.invalidMode(request.mode) }
        guard (1...256).contains(request.limit) else { throw SignalReadError.invalidLimit(request.limit) }
        if let budget = request.budget, !(1...256).contains(budget) {
            throw SignalReadError.invalidBudget(budget)
        }
        guard !request.query.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            throw SignalReadError.emptyQuery
        }

        if request.signal.kind == .topic, request.signal.model == "nmf" {
            guard case .room(let roomID) = request.signal.scope else { throw SignalReadError.unsupportedFilter }
            return try await queryRoomTopics(handle, roomID: roomID, query: request.query,
                filter: request.filter, limit: request.limit, budget: request.budget)
        }
        if request.signal.kind == .lexicon, request.signal.model == "ppmi" {
            guard case .wing(let wingID) = request.signal.scope else {
                throw SignalReadError.unsupportedFilter
            }
            // A published term space represents its complete cohort. Source filters
            // are admissible only when every contributing source is visible.
            // Never silently discard a caller's authorization filter.
            let cohort = try await wingLexiconCohort(handle, wingID: wingID, maxDocuments: wingLexiconBudget)
            let frame = LocusKit.RecallFrame(filterChain: [request.filter])
            let admitted = try await estate.getDrawers(ids: cohort.map(\.id),
                matchingFrame: frame, hydrationLevel: .structured).admissible
            guard Set(admitted.map(\.id)) == Set(cohort.map(\.id)) else {
                return SignalReadResult(resultKind: "terms", items: [], readReceipt: .init(
                    requestedSignal: request.signal, scope: request.signal.scope,
                    coverage: .init(returned: 0, complete: false), availability: "blocked",
                    reason: "scope_not_fully_authorized", actualBudget: min(32, request.limit)))
            }
            return try await queryWingLexicon(handle, wingID: wingID, term: request.query,
                limit: min(32, request.limit, request.budget ?? 32))
        }

        if request.signal.model == "arctic", request.signal.scope == .estate {
            if request.signal.kind == .dense {
                return try await queryArcticSignal(handle, query: request.query,
                    filter: request.filter, limit: request.limit, budget: request.budget)
            }
            if request.signal.kind == .centroid {
                return try await queryContainerSignal(handle, query: request.query,
                    filter: request.filter, limit: request.limit, budget: request.budget)
            }
        }
        if request.signal.kind == .dense, request.signal.model == "lsa" {
            let wings: [String]
            switch request.signal.scope {
            case .wing(let id): wings = [id]
            case .estate: wings = try await scopedLSAWings(handle).map(\.id)
            case .room: wings = []
            }
            if !wings.isEmpty {
                return try await queryScopedLSA(handle, query: request.query, wingIDs: wings,
                    filter: request.filter, limit: request.limit, budget: request.budget)
            }
        }

        let profile = RIRepresentation.resolve(
            modelID: request.signal.model == "ri" ? "random-indexing-v1" : request.signal.model)
        let started = ContinuousClock.now
        let frontier = request.budget ?? min(max(request.limit * 4, 64), 256)
        func result(availability: String, reason: String? = nil,
                    generation: String? = nil, items: [SignalReadItem] = [],
                    applied: Bool = false, actualBudget: Int = 0) -> SignalReadResult {
            let elapsed = started.duration(to: .now).components
            return SignalReadResult(items: items, readReceipt: SignalReadReceipt(
                requestedSignal: request.signal,
                appliedSignal: applied ? profile.map { SignalSelector(kind: .dense, model: $0.modelID, scope: .estate) } : nil,
                resolvedModelID: applied ? profile?.modelID : nil,
                representation: applied ? (profile == .fp32_2048 ? "fp32" : profile?.rawValue) : nil,
                generation: generation, scope: request.signal.scope,
                coverage: SignalReadCoverage(returned: items.count, complete: false),
                availability: availability, reason: reason,
                elapsedMilliseconds: Double(elapsed.seconds) * 1_000
                    + Double(elapsed.attoseconds) / 1_000_000_000_000_000,
                actualBudget: actualBudget))
        }

        // Expose only implemented, explicitly identified RI profiles. Scope/kind/model
        // combinations not yet implemented do not alias to RI or trigger
        // scope resolution that could reveal the existence of a hidden node.
        guard request.signal.kind == .dense,
              request.signal.scope == .estate,
              let profile else {
            return result(availability: "unsupported", reason: "unsupported_signal")
        }
        guard let corpus = corpusKits[handle] else {
            return result(availability: "missing", reason: "no_published_provider")
        }
        let frame = LocusKit.RecallFrame(filterChain: [request.filter])
        // This is an admission scan, never a lexical/locus ranking lane. The
        // source index supplies canonical IDs only; batches keep body hydration
        // bounded, and LocusKit loads bodies only if a content filter needs them.
        let sourceIDs = try await corpus.indexedSourceIDs().sorted()
        var admitted = Set<String>()
        for start in stride(from: 0, to: sourceIDs.count, by: 256) {
            let batch = Array(sourceIDs[start..<min(start + 256, sourceIDs.count)])
            let rows = try await estate.getDrawers(
                ids: batch, matchingFrame: frame, hydrationLevel: .structured)
            admitted.formUnion(rows.admissible.map(\.id))
        }
        guard let selected = try await corpus.queryStoredSignal(
            query: request.query, modelID: profile.modelID, limit: frontier,
            within: admitted) else {
            return result(availability: "missing", reason: "no_published_provider")
        }
        guard let generation = selected.generation else {
            return result(availability: "dirty", reason: "unpublished_generation", actualBudget: frontier)
        }

        switch selected.outcome {
        case .hits(let candidates):
            // Recheck current source access while hydrating the admitted hits;
            // source bodies always come from LocusKit, never the vector index.
            let filtered = try await estate.getDrawers(
                ids: candidates.map(\.itemID), matchingFrame: frame, hydrationLevel: .full)
            let byID = Dictionary(uniqueKeysWithValues: filtered.admissible.map { ($0.id, $0) })
            let items = candidates.compactMap { candidate -> SignalReadItem? in
                guard let drawer = byID[candidate.itemID] else { return nil }
                return SignalReadItem(id: drawer.id, room: drawer.parentNodeId,
                                      content: drawer.content, score: Double(candidate.similarity))
            }
            return result(availability: "available",
                          reason: selected.incompleteGeneration ? "incomplete_generation" : "bounded_candidate_frontier",
                          generation: generation, items: Array(items.prefix(request.limit)),
                          applied: true, actualBudget: frontier)
        case .unavailableNoFloatRows:
            if selected.incompleteGeneration {
                return result(availability: "dirty", reason: "incomplete_generation")
            }
            return result(availability: "missing", reason: "no_float_rows", actualBudget: frontier)
        case .unavailableNoVocabHit:
            return result(availability: "missing", reason: "query_vocabulary_miss", actualBudget: frontier)
        case .unavailableProviderOptOut:
            return result(availability: "missing", reason: "provider_has_no_float_lane", actualBudget: frontier)
        case .emptyQuery:
            throw SignalReadError.emptyQuery
        case .storeError(let error):
            throw error
        }
    }
}
