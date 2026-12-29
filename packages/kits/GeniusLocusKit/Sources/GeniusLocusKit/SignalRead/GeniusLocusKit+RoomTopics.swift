import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit

extension GeniusLocusKit {
    func roomTopicCohort(_ handle: EstateHandle, roomID: String,
                                 maxDocuments: Int) async throws -> [RoomTopicDocument] {
        try await roomTopicDocuments(handle, roomTopicEligible(handle, roomID: roomID, maxDocuments: maxDocuments))
    }

    /// The room's admitted drawers from the drawer rows alone, before any
    /// source text is read: callers that only need the size can stop here.
    func roomTopicEligible(_ handle: EstateHandle, roomID: String,
                           maxDocuments: Int) async throws -> [RoomTopicCandidate] {
        let estate = try estate(for: handle)
        guard corpusKits[handle] != nil, let roomUUID = UUID(uuidString: roomID),
              let room = try await estate.nodeStore.getNode(id: roomUUID),
              room.depth == 2, !room.isTombstoned else { throw RoomTopicError.invalidRoomID }
        // The room's own drawers (the room and every chest under it) in one
        // indexed query, never a page walk of the whole estate per room.
        // Drawers parented at the room itself are not chest documents and stay
        // out. Sorted by id so the membership order is stable. One document past
        // the budget is kept so an over-budget room still reads as over budget.
        guard let wingID = room.parentId, let wing = try await estate.nodeStore.getNode(id: wingID)
        else { throw RoomTopicError.invalidRoomID }
        let drawers = try await estate.drawersIn(wing: wing.displayName, room: room.displayName)
            .sorted { $0.id < $1.id }
        let roomKey = roomUUID.uuidString.lowercased()
        var eligible: [RoomTopicCandidate] = []
        for drawer in drawers {
            let state = Int64(drawer.adjectiveBitmap & 0x3f)
            let tier = Int64((drawer.adjectiveBitmap >> 6) & 0x3f)
            guard state <= 3, (tier == 0 || tier == 16), drawer.tombstonedAt == nil,
                  let chestUUID = UUID(uuidString: drawer.parentNodeId),
                  chestUUID.uuidString.lowercased() != roomKey else { continue }
            eligible.append(.init(id: drawer.id, chestID: chestUUID.uuidString.lowercased(), state: state, tier: tier))
            if eligible.count > maxDocuments { break }
        }
        return eligible
    }

    /// Resolve the candidates' source text; a candidate with no source record
    /// is left out.
    func roomTopicDocuments(_ handle: EstateHandle,
                            _ eligible: [RoomTopicCandidate]) async throws -> [RoomTopicDocument] {
        guard let corpus = corpusKits[handle] else { throw RoomTopicError.invalidRoomID }
        let source = await corpus.scopedLSAResources().source
        let records = try await source.records(for: eligible.map(\.id))
        var output: [RoomTopicDocument] = []
        for row in eligible {
            guard let record = records[row.id] else { continue }
            output.append(.init(id: record.id, chestID: row.chestID, revision: record.revision,
                digest: record.digest, text: record.effectiveDenseText,
                rawState: row.state, rawSensitivity: row.tier))
        }
        return output
    }
    nonisolated func roomTopicRevision(_ rows: [RoomTopicDocument], roomID: String) -> String {
        let identities = rows.map { "\($0.id):\($0.chestID):\($0.revision):\($0.digest):\($0.rawState):\($0.rawSensitivity)" }
        return CorpusContentDigest.digest(Data((roomID.lowercased() + "\n" + identities.joined(separator: "\n")).utf8))
    }

    /// The room's admitted membership from the drawer rows alone (id, chest,
    /// state, tier per admitted drawer, in id order): what a build's
    /// still-current check compares, so the check is one indexed room read
    /// and never a second resolution of every source record. A drawer's
    /// content is immutable per id (`LocusDrawerCorpusContentSource`), so the
    /// same membership is the same cohort.
    nonisolated func roomTopicMembership(_ eligible: [RoomTopicCandidate]) -> [String] {
        eligible.map { "\($0.id):\($0.chestID):\($0.state):\($0.tier)" }
    }
}
