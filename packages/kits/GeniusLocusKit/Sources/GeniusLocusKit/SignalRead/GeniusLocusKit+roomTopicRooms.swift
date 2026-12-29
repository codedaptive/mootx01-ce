import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit

extension GeniusLocusKit {
    /// Canonical Locus nodes are authoritative; Corpus backing is used only
    /// for sparse source text and the existing basis/vector stores.
    func roomTopicRooms(_ handle: EstateHandle) async throws -> [(id: String, name: String)] {
        let estate = try estate(for: handle)
        guard let root = try await estate.nodeStore.rootNode() else { return [] }
        let wings = try await estate.nodeStore.childNodes(parentId: root.id).filter { !$0.isTombstoned }.map(\.id)
        return try await liveRooms(of: wings, in: estate)
    }

    /// The live rooms of the named wings only, sorted by id: one child read
    /// per wing, so the import tail's topic pass scales with the wings the
    /// import touched, not with the estate.
    func roomTopicRooms(_ handle: EstateHandle, inWings wingIDs: [String]) async throws -> [(id: String, name: String)] {
        let estate = try estate(for: handle)
        let wings = try wingIDs.map { id -> UUID in
            guard let uuid = UUID(uuidString: id) else { throw ScopedLSAError.invalidWingID }
            return uuid
        }
        return try await liveRooms(of: wings, in: estate)
    }

    private func liveRooms(of wings: [UUID], in estate: Estate) async throws -> [(id: String, name: String)] {
        var rooms: [(id: String, name: String)] = []
        for wing in wings {
            for room in try await estate.nodeStore.childNodes(parentId: wing) where !room.isTombstoned {
                rooms.append((room.id.uuidString.lowercased(), room.displayName))
            }
        }
        return rooms.sorted { $0.id < $1.id }
    }
}
