import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit

extension GeniusLocusKit {
    /// Q03 selected source read. Each wing projects into its own trained LSA
    /// space; merge uses reciprocal rank only, never vector coordinates.
    public func queryScopedLSA(_ handle: EstateHandle, query: String,
                               wingIDs: [String], filter: LocusKit.Filter = .all([]),
                               limit: Int = 10,
                               budget: Int? = nil,
                               expectedGeneration: String? = nil) async throws -> SignalReadResult {
        try requireMounted(handle, verb: "queryScopedLSA")
        guard (1...256).contains(limit) else { throw SignalReadError.invalidLimit(limit) }
        if let budget, !(1...256).contains(budget) { throw SignalReadError.invalidBudget(budget) }
        guard !query.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            throw SignalReadError.emptyQuery
        }
        if expectedGeneration != nil && wingIDs.count != 1 {
            throw ScopedLSAError.generationMismatch
        }
        let estate = try estate(for: handle)
        guard let corpus = corpusKits[handle] else { throw ScopedLSAError.invalidWingID }
        let resources = await corpus.scopedLSAResources()
        let index = ScopedLSAIndex(storage: resources.storage, vectorStore: resources.vectorStore)
        let requestedScope: SignalScope = wingIDs.count == 1 ? .wing(wingIDs[0]) : .estate
        let selector = SignalSelector(kind: .dense, model: "lsa", scope: requestedScope)
        let frontier = budget ?? min(256, max(limit * 4, 64))
        let wings = Set(try await scopedLSAWings(handle).map(\.id))
        var rankScore: [String: Double] = [:]
        var generations: [String: String] = [:]
        for wingID in Set(wingIDs.map { $0.lowercased() }).sorted() where wings.contains(wingID) {
            let cohort = try await scopedLSACohort(handle, wingID: wingID,
                                                    maxDocuments: 10_000_000)
            let frame = LocusKit.RecallFrame(filterChain: [filter])
            var allowedIDs = Set<String>()
            for start in stride(from: 0, to: cohort.count, by: 256) {
                let ids = Array(cohort[start..<min(start + 256, cohort.count)].map(\.id))
                let rows = try await estate.getDrawers(ids: ids, matchingFrame: frame,
                                                       hydrationLevel: .structured)
                allowedIDs.formUnion(rows.admissible.map(\.id))
            }
            guard let read = try await index.queryWingLSA(
                query: query, wingID: wingID, limit: frontier,
                currentDocuments: cohort, allowedIDs: allowedIDs) else { continue }
            if let expectedGeneration, read.generation != expectedGeneration {
                throw ScopedLSAError.generationMismatch
            }
            generations[wingID] = read.generation
            for (rank, match) in read.matches.enumerated() {
                rankScore[match.itemID, default: 0] += 1.0 / Double(60 + rank + 1)
            }
        }
        if expectedGeneration != nil && generations.isEmpty {
            throw ScopedLSAError.generationMismatch
        }
        let ranked = rankScore.sorted { $0.value == $1.value ? $0.key < $1.key : $0.value > $1.value }
        let frame = LocusKit.RecallFrame(filterChain: [filter])
        let rows = try await estate.getDrawers(ids: ranked.map(\.key), matchingFrame: frame,
                                               hydrationLevel: .full)
        let byID = Dictionary(uniqueKeysWithValues: rows.admissible.map { ($0.id, $0) })
        let items = ranked.compactMap { pair -> SignalReadItem? in
            guard let drawer = byID[pair.key] else { return nil }
            return .init(id: drawer.id, room: drawer.parentNodeId,
                         content: drawer.content, score: pair.value)
        }
        let single = wingIDs.count == 1 ? generations[wingIDs[0].lowercased()] : nil
        let receipt = SignalReadReceipt(
            requestedSignal: selector, appliedSignal: generations.isEmpty ? nil : selector,
            resolvedModelID: wingIDs.count == 1 ? try? ScopedLSAIndex.modelID(wingID: wingIDs[0]) : nil,
            representation: generations.isEmpty ? nil : "lsa-fp32",
            generation: single, scopeGenerations: generations.isEmpty ? nil : generations,
            scope: requestedScope,
            coverage: .init(returned: min(limit, items.count), complete: false),
            availability: generations.isEmpty ? "missing" : "available",
            reason: generations.isEmpty ? "no_published_provider" : "bounded_candidate_frontier",
            actualBudget: frontier)
        return .init(items: Array(items.prefix(limit)), readReceipt: receipt)
    }
}
