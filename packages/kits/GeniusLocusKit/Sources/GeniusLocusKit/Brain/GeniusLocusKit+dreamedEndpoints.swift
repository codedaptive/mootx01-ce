import Foundation
import LocusKit

extension GeniusLocusKit {
    /// The wing and room of each endpoint drawer, or the id of the first
    /// endpoint that is absent, tombstoned, or has no resolvable placement.
    static func dreamedEndpoints(
        _ estate: LocusKit.Estate, _ a: String, _ b: String
    ) async throws -> DreamedEndpoints {
        var placed: [(wing: String, room: String)] = []
        for id in [a, b] {
            guard let drawer = try await estate.getDrawers(ids: [id]).first(where: { $0.id == id }),
                  drawer.tombstonedAt == nil else {
                return .missing(drawerID: id)
            }
            let names = try await estate.resolveNodeNames(parentNodeIds: [drawer.parentNodeId])
            guard let place = names[drawer.parentNodeId], !place.wing.isEmpty, !place.room.isEmpty else {
                return .missing(drawerID: id)
            }
            placed.append(place)
        }
        return .placed(source: placed[0], target: placed[1])
    }
}
