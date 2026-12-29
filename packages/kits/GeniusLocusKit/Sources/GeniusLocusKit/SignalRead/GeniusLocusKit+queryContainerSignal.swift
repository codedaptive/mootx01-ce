import CorpusKit
import Foundation
import LocusKit
import QueueKit
import SynapseKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Q04: rank current published container means, then attach source-owned
    /// evidence from the requested access filter. Every candidate is checked
    /// against today's cohort before its score can enter the frontier. Frozen
    /// handles report missing checkpoints after checking for a published provider.
    ///
    /// Entry checks, in this order: a quiesced or draining estate throws
    /// `GeniusLocusKitError.estateQuiesced`; then a bad limit, budget or empty
    /// query throws its `SignalReadError`; then a stale handle (closed, never
    /// opened on this kit, or mid-close) throws `GeniusLocusKitError.estateNotOpen`.
    public func queryContainerSignal(_ handle: EstateHandle, query: String,
                                     filter: LocusKit.Filter = .all([]), limit: Int = 10,
                                     budget: Int? = nil) async throws -> SignalReadResult {
        try requireMounted(handle, verb: "queryContainerSignal")
        guard (1...256).contains(limit) else { throw SignalReadError.invalidLimit(limit) }
        if let budget, !(1...256).contains(budget) { throw SignalReadError.invalidBudget(budget) }
        guard !query.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            throw SignalReadError.emptyQuery
        }
        let estate = try estate(for: handle)
        let frontier = budget ?? min(max(limit * 4, 64), 256)
        let selector = SignalSelector(kind: .centroid, model: "arctic", scope: .estate)
        let started = ContinuousClock.now
        func result(_ items: [SignalReadItem], modelID: String? = nil,
                    generation: Int64? = nil, reason: String) -> SignalReadResult {
            let elapsed = started.duration(to: .now).components
            return .init(resultKind: "containers", items: items, readReceipt: .init(
                requestedSignal: selector, appliedSignal: modelID == nil ? nil : selector,
                resolvedModelID: modelID, representation: modelID == nil ? nil : "arctic-centroid-fp32",
                generation: generation.map(String.init), scope: .estate,
                coverage: .init(returned: items.count, complete: false),
                availability: modelID == nil ? "missing" : "available", reason: reason,
                elapsedMilliseconds: Double(elapsed.seconds) * 1_000
                    + Double(elapsed.attoseconds) / 1_000_000_000_000_000,
                actualBudget: frontier))
        }
        guard let source = spanRerankSources[handle], let vectors = vectorStores[handle] else {
            return result([], reason: "no_published_provider")
        }
        guard !matrixFrozenHandles.contains(handle) else {
            return result([], reason: "frozen_checkpoints_unavailable")
        }
        let queryVector = try await source.encoder.encodeQuery(query)
        guard !queryVector.isEmpty else { return result([], reason: "query_vector_unavailable") }
        let generation = try await vectors.servingGeneration(for: source.encoder.modelID)
        let current = try await containerCohorts(handle, modelID: source.encoder.modelID,
                                                  maxSources: 10_000_000)
        let checkpoints = try await factCheckpoints(handle)
        let frame = LocusKit.RecallFrame(filterChain: [filter])
        var accepted: [String: (ContainerCheckpoint, [String])] = [:]
        for (nodeID, cohort) in current {
            guard let data = try await checkpoints.read(id: Self.centroidID(nodeID),
                stream: Self.centroidStream),
                  let checkpoint = try? JSONDecoder().decode(ContainerCheckpoint.self, from: data),
                  checkpoint.modelID == source.encoder.modelID,
                  checkpoint.spanGeneration == generation,
                  checkpoint.revision == cohort.revision,
                  checkpoint.distinctSourceCount >= 3,
                  // The revision digests every member's id, placement, content
                  // version and span count, so with the member count it proves
                  // the checkpoint was folded from today's exact cohort.
                  checkpoint.distinctSourceCount == cohort.sourceIDs.count else { continue }
            let admitted = try await estate.getDrawers(ids: cohort.sourceIDs,
                matchingFrame: frame, hydrationLevel: .structured)
            let sourceIDs = admitted.admissible.map(\.id).sorted()
            guard !sourceIDs.isEmpty else { continue }
            accepted[nodeID] = (checkpoint, sourceIDs)
        }
        let hits = try await vectors.nearestContainers(queryVector: queryVector,
            spanModelID: source.encoder.modelID, spanGeneration: generation,
            admittedRevisions: accepted.mapValues { $0.0.revision }, limit: frontier)
        var items: [SignalReadItem] = []
        for hit in hits.prefix(limit) {
            guard let (checkpoint, sourceIDs) = accepted[hit.nodeID],
                  let nodeUUID = UUID(uuidString: hit.nodeID),
                  let node = try await estate.nodeStore.getNode(id: nodeUUID),
                  !node.isTombstoned, node.depth > 0
            else { continue }
            let hydrated = try await estate.getDrawers(ids: Array(sourceIDs.prefix(3)),
                matchingFrame: frame, hydrationLevel: .full)
            let representatives = hydrated.admissible.map { drawer in
                SignalReadItem(id: drawer.id, room: drawer.parentNodeId,
                    content: drawer.content, score: Double(hit.score))
            }
            guard !representatives.isEmpty else { continue }
            let evidence = SignalContainerEvidence(distinctSourceCount: checkpoint.distinctSourceCount,
                spanCount: checkpoint.spanCount, representativeSources: representatives)
            items.append(.init(id: hit.nodeID, room: node.parentId?.uuidString.lowercased() ?? "",
                               content: node.displayName, score: Double(hit.score), container: evidence))
        }
        guard try await vectors.servingGeneration(for: source.encoder.modelID) == generation else {
            throw ContainerVectorError.generationChanged
        }
        return result(items, modelID: source.encoder.modelID, generation: generation,
                      reason: "bounded_candidate_frontier")
    }
}
