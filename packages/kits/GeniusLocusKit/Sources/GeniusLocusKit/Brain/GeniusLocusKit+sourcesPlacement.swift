import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit
import SubstrateTypes

extension GeniusLocusKit {
    /// The wings and rooms an import's sources sit in (`sourcesPlacement`).
    struct SourcesPlacement {
        /// Admitted source ids found among the import's ids.
        var sources = Set<String>()
        /// Lowercase ids of the wings holding at least one of them.
        var wings = Set<String>()
        /// Room id -> (room name, owning wing id) for the rooms holding one.
        var rooms: [String: (name: String, wing: String)] = [:]
    }

    /// Where an import's sources sit: the wings and rooms holding at least
    /// one admitted source among `ids`, from the sources' own drawer rows and
    /// node chains. It reads one batched drawer query and one node read per
    /// distinct parent, and no wing cohort, so the import tail's cost follows
    /// what it wrote and not the size of the estate.
    func sourcesPlacement(_ handle: EstateHandle, ids: [String]) async throws -> SourcesPlacement {
        let estate = try estate(for: handle)
        var placement = SourcesPlacement()
        guard !ids.isEmpty else { return placement }
        let drawers = try await estate.getDrawers(ids: ids)
        // parent node id -> (wing, room) of its chain; most sources of one
        // import share a few parents. A nil value is a chain with no live wing.
        var chains: [String: (wing: String, room: (id: String, name: String)?)?] = [:]
        for drawer in drawers where Self.wingLexiconAdmits(drawer) {
            if chains[drawer.parentNodeId] == nil {
                var room: (id: String, name: String)?
                var wing: String?
                var next = UUID(uuidString: drawer.parentNodeId)
                while let nodeID = next, let node = try await estate.nodeStore.getNode(id: nodeID) {
                    if node.isTombstoned { break }
                    if node.depth == 1 { wing = node.id.uuidString.lowercased(); break }
                    if node.depth == 2 { room = (node.id.uuidString.lowercased(), node.displayName) }
                    next = node.parentId
                }
                chains[drawer.parentNodeId] = .some(wing.map { (wing: $0, room: room) })
            }
            guard let chain = chains[drawer.parentNodeId], let found = chain else { continue }
            placement.sources.insert(drawer.id)
            placement.wings.insert(found.wing)
            if let room = found.room { placement.rooms[room.id] = (room.name, found.wing) }
        }
        return placement
    }
}
