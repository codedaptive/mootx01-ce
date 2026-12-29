import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Capture/rewrite/removal hook. Both snapshots are supplied by the
    /// canonical writer so moves also invalidate the previous wing.
    public func foldWingLexiconMutation(_ handle: EstateHandle, previous: Drawer?,
        current: Drawer?, now: Date) async throws {
        guard let corpus = corpusKits[handle] else { return }
        let estate = try estate(for: handle)
        if await estate.hasSourceMutationObserver { return }
        let storage = await corpus.scopedLSAResources().storage
        let store = WingLexiconStore(storage: storage)
        func wing(_ drawer: Drawer?) async throws -> String? {
            guard let drawer else { return nil }
            var id = UUID(uuidString: drawer.parentNodeId)
            while let nodeID = id, let node = try await estate.nodeStore.getNode(id: nodeID) {
                if node.depth == 1 { return node.id.uuidString.lowercased() }
                id = node.parentId
            }
            return nil
        }
        let oldWing = try await wing(previous), newWing = try await wing(current)
        // Separate backing stores have no shared commit boundary. Record
        // explicit owed repair; a rebuild must read the authoritative cohort.
        for wingID in Set([oldWing, newWing].compactMap { $0 }).sorted() {
            try await store.markDirty(wingID: wingID, reason: "nonAtomicBacking", now: now)
        }
    }
}
