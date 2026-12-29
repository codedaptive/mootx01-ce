// GeniusLocusKit+EstateNodeTree.swift: the estate node-tree read verb.
// Covered by EstateNodeTreeTests (integration) and, for the assembly
// rules, EstateNodeTreeAssemblerTests.

import LocusKit

extension GeniusLocusKit {
    /// The estate's wings, rooms and chests with live drawer counts and
    /// hidden flags, in pre-order (S-517 items 1-2, LOCUSKIT_SPEC § 12).
    ///
    /// Wings and rooms come in lookup-name order, chests in name order (key
    /// order). Each container, a room's direct set and each chest, is read
    /// once; its live count and its visible count (rows whose sensitivity is
    /// bulk-exportable) come from the same rows. A node is hidden when its
    /// subtree has no visible drawer; a hidden node carries no name and a
    /// chest never does. Ids are lowercase. An estate with no root node
    /// gives `EstateNodeTree(rootId: "", nodes: [])`.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` when `handle` is not
    ///   open; storage errors are rethrown.
    public func estateNodeTree(in handle: EstateHandle) async throws -> EstateNodeTree {
        let estate = try estate(for: handle)
        let nodeStore = await estate.nodeStore
        guard let root = try await nodeStore.rootNode() else {
            return EstateNodeTree(rootId: "", nodes: [])
        }
        let rootId = root.id.uuidString.lowercased()
        var wings: [EstateNodeTreeAssembler.Wing] = []
        for wing in try await nodeStore.childNodes(parentId: root.id) where wing.depth == 1 {
            var rooms: [EstateNodeTreeAssembler.Room] = []
            for room in try await nodeStore.childNodes(parentId: wing.id) where room.depth == 2 {
                var chests: [EstateNodeTreeAssembler.Chest] = []
                for chest in try await nodeStore.activeChests(roomId: room.id) {
                    let id = chest.id.uuidString.lowercased()
                    chests.append(.init(id: id, tally: try await containerTally(id, in: estate)))
                }
                let id = room.id.uuidString.lowercased()
                rooms.append(.init(id: id, name: room.displayName,
                                   direct: try await containerTally(id, in: estate), chests: chests))
            }
            wings.append(.init(id: wing.id.uuidString.lowercased(), name: wing.displayName, rooms: rooms))
        }
        return EstateNodeTreeAssembler.assemble(rootId: rootId, wings: wings)
    }

    /// One read of the live drawers filed directly on a container; the
    /// visible count uses the downward sensitivity decode, as the estate
    /// map does.
    private func containerTally(_ containerId: String, in estate: Estate) async throws -> EstateNodeTreeAssembler.Tally {
        let drawers = try await estate.drawersIn(containerNodeId: containerId)
        return .init(live: drawers.count,
                     visible: drawers.filter { $0.adjectiveSensitivity.isBulkExportable }.count)
    }
}
