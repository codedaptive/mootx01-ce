import CorpusKit
import Foundation
import LocusKit
import QueueKit
import SynapseKit
import SubstrateTypes

extension GeniusLocusKit {
    internal static var centroidStream: StreamID { StreamID(rawValue: "p05-container-centroids") }
    internal static func centroidID(_ nodeID: String) -> JobID { JobID(rawValue: nodeID.lowercased()) }

    static var centroidRefreshStream: StreamID { StreamID(rawValue: "p05-container-refresh") }
    static var centroidRefreshID: JobID { JobID(rawValue: "state") }

    /// An estate that holds no drawer when its substores are wired was born
    /// empty: every source it will ever hold arrives through a keyed fold (a
    /// span batch, the encode rider), so it owes no full rebuild. Writes the
    /// clean token when no token exists yet; an estate with drawers and no
    /// token stays owed.
    func noteContainerCentroidsBornEmpty(_ handle: EstateHandle, now: Date) async throws {
        let checkpoints = try await factCheckpoints(handle)
        guard try await checkpoints.read(id: Self.centroidRefreshID, stream: Self.centroidRefreshStream) == nil,
              try await estate(for: handle).countDrawerRows() == 0 else { return }
        _ = try await checkpoints.compareAndSwap(id: Self.centroidRefreshID, stream: Self.centroidRefreshStream,
            expected: nil, payload: Data("clean".utf8),
            stamp: HLC(physicalTime: Int64(now.timeIntervalSince1970 * 1000), logicalCount: 0, nodeID: 0))
    }

    func containerCentroidsOwed(_ handle: EstateHandle) async throws -> Bool {
        let checkpoints = try await factCheckpoints(handle)
        let state = try await checkpoints.read(id: Self.centroidRefreshID,
                                               stream: Self.centroidRefreshStream)
        return state != Data("clean".utf8)
    }

    /// Called once after the existing span debt batch empties. An event that
    /// changes the dirty token during the rebuild keeps the debt owed.
    func settleContainerCentroids(_ handle: EstateHandle, now: Date) async throws -> Bool {
        guard vectorStores[handle] != nil else { return false }
        let checkpoints = try await factCheckpoints(handle)
        let old = try await checkpoints.read(id: Self.centroidRefreshID,
                                             stream: Self.centroidRefreshStream)
        guard old != Data("clean".utf8) else { return false }
        _ = try await rebuildContainerCentroids(handle, now: now)
        let stamp = HLC(physicalTime: EpochMillis.from(now),
                        logicalCount: 0, nodeID: 0)
        return try await checkpoints.compareAndSwap(id: Self.centroidRefreshID,
            stream: Self.centroidRefreshStream, expected: old,
            payload: Data("clean".utf8), stamp: stamp)
    }

    private func activeContainerNodes(_ estate: LocusKit.Estate) async throws -> [LocusKit.Node] {
        guard let root = try await estate.nodeStore.rootNode() else { return [] }
        var nodes = try await estate.nodeStore.childNodes(parentId: root.id)
        var cursor = 0
        while cursor < nodes.count {
            let children = try await estate.nodeStore.childNodes(parentId: nodes[cursor].id)
            nodes.append(contentsOf: children)
            cursor += 1
        }
        return nodes
    }

    /// Treat the next `count` container-centroid commits as lost races (test
    /// seam): the commit is skipped and the fold throws `CancellationError`,
    /// exactly as when a concurrent fold changed a lane row first.
    internal func forceCentroidCommitLossesForTests(_ count: Int) {
        centroidCommitLossesForTests = count
    }
}
