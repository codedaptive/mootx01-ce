import CorpusKit
import Foundation
import LocusKit
import QueueKit
import SynapseKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Q01: direct Arctic source retrieval across the admitted serving span
    /// rows. This path does not ask BM25 for a candidate head or re-encode any
    /// document. Query encoding uses the estate's already registered encoder.
    public func queryArcticSignal(_ handle: EstateHandle, query: String,
                                  filter: LocusKit.Filter = .all([]), limit: Int = 10,
                                  budget: Int? = nil) async throws -> SignalReadResult {
        try requireMounted(handle, verb: "queryArcticSignal")
        guard (1...256).contains(limit) else { throw SignalReadError.invalidLimit(limit) }
        if let budget, !(1...256).contains(budget) { throw SignalReadError.invalidBudget(budget) }
        guard !query.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            throw SignalReadError.emptyQuery
        }
        let estate = try estate(for: handle)
        let signal = SignalSelector(kind: .dense, model: "arctic", scope: .estate)
        let started = ContinuousClock.now
        let frontier = budget ?? min(max(limit * 4, 64), 256)
        func receipt(availability: String, reason: String?, modelID: String? = nil,
                     generation: String? = nil, items: [SignalReadItem] = []) -> SignalReadResult {
            let elapsed = started.duration(to: .now).components
            return .init(items: items, readReceipt: .init(
                requestedSignal: signal,
                appliedSignal: modelID == nil ? nil : signal,
                resolvedModelID: modelID, representation: modelID == nil ? nil : "arctic-int8-span",
                generation: generation, scope: .estate,
                coverage: .init(returned: items.count, complete: false),
                availability: availability, reason: reason,
                elapsedMilliseconds: Double(elapsed.seconds) * 1_000
                    + Double(elapsed.attoseconds) / 1_000_000_000_000_000,
                actualBudget: frontier))
        }
        guard let source = spanRerankSources[handle], let vectors = vectorStores[handle] else {
            return receipt(availability: "missing", reason: "no_published_provider")
        }
        let queryVector = try await source.encoder.encodeQuery(query)
        guard !queryVector.isEmpty else {
            return receipt(availability: "missing", reason: "query_vector_unavailable")
        }
        // LocusKit authorizes source IDs before Synapse's per-source max and
        // candidate frontier. SpanContentVersion filters obsolete rewrites at
        // that same boundary rather than spending the frontier on stale rows.
        let frame = LocusKit.RecallFrame(filterChain: [filter])
        var versions: [String: String] = [:]
        var cursor: String?
        repeat {
            let page = try await estate.activeDrawersAfter(id: cursor, limit: 256)
            guard !page.isEmpty else { break }
            cursor = page.last?.id
            let admitted = try await estate.getDrawers(ids: page.map(\.id),
                matchingFrame: frame, hydrationLevel: .structured)
            let allowed = Set(admitted.admissible.map(\.id))
            for drawer in page {
                let tier = (drawer.adjectiveBitmap >> 6) & 0x3f
                guard allowed.contains(drawer.id), (drawer.adjectiveBitmap & 0x3f) <= 3,
                      tier == 0 || tier == 16 else { continue }
                versions[drawer.id] = SpanContentVersion.fnv1a64(drawer.content)
            }
            if page.count < 256 { break }
        } while true
        try Task.checkCancellation()
        // CorpusKit tombstones leave the admitted set before the span read, so a
        // tombstoned drawer's spans are neither read nor ranked into the frontier.
        let tombstoned = try await liveContentFilter(for: handle).removed(among: Set(versions.keys))
        if !tombstoned.isEmpty { versions = versions.filter { !tombstoned.contains($0.key) } }
        let hits = try await ArcticSpanReader(vectors: vectors).read(
            queryVector: queryVector, modelID: source.encoder.modelID,
            admittedSourceVersions: versions, limit: frontier)
        let hydrated = try await estate.getDrawers(ids: hits.map(\.sourceID),
            matchingFrame: frame, hydrationLevel: .full)
        let byID = Dictionary(uniqueKeysWithValues: hydrated.admissible.map { ($0.id, $0) })
        let items = hits.compactMap { hit -> SignalReadItem? in
            guard let drawer = byID[hit.sourceID],
                  SpanContentVersion.fnv1a64(drawer.content) == hit.contentVersion else { return nil }
            return .init(id: drawer.id, room: drawer.parentNodeId,
                         content: drawer.content, score: Double(hit.score))
        }
        return receipt(availability: "available", reason: "bounded_candidate_frontier",
                       modelID: source.encoder.modelID,
                       generation: hits.first.map { String($0.generation) },
                       items: Array(items.prefix(limit)))
    }
}
