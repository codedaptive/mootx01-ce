import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit

extension GeniusLocusKit {
    /// Q06 selected room topic view: rank chest vectors only after the whole
    /// basis cohort is checked against today's Locus roster. Source filters
    /// enter before candidate ranking; returned evidence is hydrated anew.
    public func queryRoomTopics(_ handle: EstateHandle, roomID: String, query: String,
                                filter: LocusKit.Filter = .all([]), limit: Int = 10,
                                evidenceLimit: Int = 3, budget: Int? = nil) async throws -> SignalReadResult {
        try requireMounted(handle, verb: "queryRoomTopics")
        guard (1...256).contains(limit) else { throw SignalReadError.invalidLimit(limit) }
        guard (1...256).contains(evidenceLimit) else { throw SignalReadError.invalidLimit(evidenceLimit) }
        if let budget, !(1...256).contains(budget) { throw SignalReadError.invalidBudget(budget) }
        guard !query.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else { throw SignalReadError.emptyQuery }
        let estate = try estate(for: handle)
        guard let corpus = corpusKits[handle] else { throw RoomTopicError.invalidRoomID }
        let resources = await corpus.scopedLSAResources()
        let cohort = try await roomTopicCohort(handle, roomID: roomID, maxDocuments: 10_000_000)
        let frame = LocusKit.RecallFrame(filterChain: [filter])
        var allowed = Set<String>()
        for start in stride(from: 0, to: cohort.count, by: 256) {
            let ids = Array(cohort[start..<min(start + 256, cohort.count)].map(\.id))
            let rows = try await estate.getDrawers(ids: ids, matchingFrame: frame,
                                                   hydrationLevel: .structured)
            allowed.formUnion(rows.admissible.map(\.id))
        }
        let frontier = budget ?? min(256, max(limit * 4, 64))
        let read = try await RoomTopicStore(storage: resources.storage, vectorStore: resources.vectorStore)
            .query(roomID: roomID, query: query, limit: frontier,
                   currentDocuments: cohort, allowedSourceIDs: allowed)
        let selector = SignalSelector(kind: .topic, model: "nmf", scope: .room(roomID.lowercased()))
        var items: [SignalReadItem] = []
        if let read {
            for chest in read.chests.prefix(limit) {
                let evidenceRows = try await estate.getDrawers(ids: chest.sourceIDs,
                    matchingFrame: frame, hydrationLevel: .full)
                let evidence = Array(evidenceRows.admissible.prefix(evidenceLimit)).map {
                    SignalReadItem(id: $0.id, room: roomID, content: $0.content, score: chest.score)
                }
                guard !evidence.isEmpty else { continue }
                let name = try await estate.nodeStore.getNode(id: UUID(uuidString: chest.chestID)!)?.displayName ?? chest.chestID
                let labels = read.topics.first(where: { $0.index == chest.strongestTopic })?.labels ?? []
                items.append(.init(id: chest.chestID, room: roomID, content: name,
                    score: chest.score, container: .init(distinctSourceCount: chest.sourceIDs.count,
                        spanCount: 0, representativeSources: evidence),
                    topic: .init(labels: Array(Set(labels)).sorted(), topicSpace: read.generation,
                        memberSourceIDs: chest.sourceIDs)))
            }
        }
        let receipt = SignalReadReceipt(requestedSignal: selector,
            appliedSignal: read == nil ? nil : selector, resolvedModelID: read?.modelID,
            representation: read == nil ? nil : "nmf-fp32", generation: read?.generation,
            scope: .room(roomID.lowercased()),
            coverage: .init(eligible: cohort.count, indexed: read == nil ? nil : cohort.count,
                            returned: items.count, complete: read == nil ? nil : true),
            availability: read == nil ? "missing" : "available",
            reason: read == nil ? "no_current_room_topics" : "bounded_candidate_frontier",
            actualBudget: frontier)
        return .init(resultKind: "containers", items: items, readReceipt: receipt)
    }
}
