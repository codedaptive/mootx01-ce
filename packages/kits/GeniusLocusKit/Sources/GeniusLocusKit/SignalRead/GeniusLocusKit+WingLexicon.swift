import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import SubstrateML

extension GeniusLocusKit {
    /// Q05 term neighbors. A source rewrite, move, deletion, or changed privacy
    /// state invalidates the published generation before it can be read.
    public func queryWingLexicon(_ handle: EstateHandle, wingID: String,
                                 term: String, limit: Int = 32) async throws -> SignalReadResult {
        try requireMounted(handle, verb: "queryWingLexicon")
        guard (1...32).contains(limit) else { throw SignalReadError.invalidLimit(limit) }
        guard !term.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            throw SignalReadError.emptyQuery
        }
        guard let corpus = corpusKits[handle] else { throw WingLexiconError.unavailable }
        let storage = await corpus.scopedLSAResources().storage
        let normalizedWing = wingID.lowercased()
        let selector = SignalSelector(kind: .lexicon, model: "ppmi", scope: .wing(normalizedWing))
        let modelID = try WingLexiconStore.modelID(wingID: normalizedWing)
        let store = WingLexiconStore(storage: storage)
        let cohort = try await wingLexiconCohort(handle, wingID: normalizedWing, maxDocuments: wingLexiconBudget)
        let revision = wingLexiconRevision(cohort, wingID: normalizedWing)
        let current = try await store.isCurrent(wingID: normalizedWing, membershipRevision: revision)
        var read: WingLexiconRead?
        if current { read = try await store.neighbours(wingID: normalizedWing, term: term, limit: limit) }
        let items = (read?.neighbours ?? []).map {
            SignalReadItem(id: $0.termID, room: normalizedWing, content: $0.termID, score: $0.score)
        }
        let receipt = SignalReadReceipt(requestedSignal: selector,
            appliedSignal: read == nil ? nil : selector, resolvedModelID: modelID,
            representation: read == nil ? nil : "ppmi-int16", generation: read?.generation,
            scope: .wing(normalizedWing), candidateOrigin: "selected_signal",
            coverage: .init(eligible: cohort.count, indexed: read == nil ? nil : cohort.count,
                            returned: items.count, complete: read != nil),
            availability: read == nil ? "missing" : "available",
            reason: read == nil ? "stale_or_unpublished_generation" : nil,
            actualBudget: limit)
        return SignalReadResult(resultKind: "terms", items: items, readReceipt: receipt)
    }

    /// Public query preparation for an explicit shaped-recall lexicon option.
    /// Returns the original bytes when no current wing generation is usable.
    public func expandWingLexiconQuery(_ handle: EstateHandle, query: String,
                                       wingID: String, maxExpansionTerms: Int = 8,
                                       maxUTF8Bytes: Int = 256) async throws -> WingExpandedQuery {
        guard maxExpansionTerms > 0 else {
            return WingExpandedQuery(text: query, addedTerms: [], generation: nil)
        }
        var bySeed: [String: [PPMINeighbour]] = [:]
        var generation: String?
        for seed in Set(defaultKeywordTokens(query)).sorted() {
            let read = try await queryWingLexicon(handle, wingID: wingID, term: seed, limit: 32)
            guard read.readReceipt.availability == "available" else { continue }
            if let existing = generation, existing != read.readReceipt.generation { continue }
            generation = read.readReceipt.generation
            bySeed[seed] = read.items.map { PPMINeighbour(termID: $0.id, score: $0.score) }
        }
        return WingLexiconExpansion.expand(query: query, neighbours: bySeed,
            generation: generation, maxTerms: maxExpansionTerms, maxUTF8Bytes: maxUTF8Bytes)
    }

    /// Expands only the sparse query text. The entire caller recall request,
    /// including filters, scope, origin, limits, and fallback, is preserved.
    ///
    /// - Parameter now: the caller's instant (GENIUSLOCUSKIT_SPEC I-8); the
    ///   recall runs at it.
    public func recallWithWingLexicon(_ handle: EstateHandle, request: GLKRecallRequest,
                                      wingID: String, maxExpansionTerms: Int = 0,
                                      maxUTF8Bytes: Int = 256,
                                      now: Date) async throws -> GLKRecallResult {
        guard maxExpansionTerms > 0, let query = request.queryText, !query.isEmpty else {
            return try await recall(handle, request, now: now)
        }
        var bySeed: [String: [PPMINeighbour]] = [:]
        var generation: String?
        for seed in Set(defaultKeywordTokens(query)).sorted() {
            let read = try await queryWingLexicon(handle, wingID: wingID, term: seed, limit: 32)
            guard read.readReceipt.availability == "available" else { continue }
            if let existing = generation, existing != read.readReceipt.generation { continue }
            generation = read.readReceipt.generation
            bySeed[seed] = read.items.map { PPMINeighbour(termID: $0.id, score: $0.score) }
        }
        let expanded = WingLexiconExpansion.expand(query: query, neighbours: bySeed,
            generation: generation, maxTerms: maxExpansionTerms, maxUTF8Bytes: maxUTF8Bytes)
        guard !expanded.addedTerms.isEmpty else { return try await recall(handle, request, now: now) }
        let next = GLKRecallRequest(frame: request.frame, mode: request.mode,
            scoring: request.scoring, limit: request.limit, fallback: request.fallback,
            queryText: expanded.text, traceLimit: request.traceLimit, origin: request.origin,
            recallShape: request.recallShape, door: request.door,
            composition: request.composition, frontierK: request.frontierK,
            anomalousFilter: request.anomalousFilter, subSpanScoring: request.subSpanScoring,
            rerankDirective: request.rerankDirective, chestDiversity: request.chestDiversity)
        return try await recall(handle, next, now: now)
    }
}
