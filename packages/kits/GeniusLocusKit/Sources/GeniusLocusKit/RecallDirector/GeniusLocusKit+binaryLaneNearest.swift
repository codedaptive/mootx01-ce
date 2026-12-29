// GeniusLocusKit+binaryLaneNearest.swift — GeniusLocusKit
//
// Part of the FETCH stage of the union-best recall; GeniusLocusKit+recallFetch.swift's
// header gives the stage's read order.

import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import LocusKit
import SynapseKit

extension GeniusLocusKit {
    /// The binary lanes' nearest read (Lane A, Lane B). Without a scope it
    /// is the store's resident index over the whole estate
    /// (`VectorStore.findNearest`). Under a named scope it reads the scope's
    /// stored engrams at vector index 0 in one batched call (the read the
    /// Hamming back-fill makes) and ranks them here (`scopedBinaryNearest`),
    /// so the lane's top `limit` is the scope's own.
    ///
    /// Both reads drop CorpusKit-tombstoned content (`LiveContentFilter`): the
    /// estate-wide read widens past tombstoned rows to fill `limit`; a scope
    /// loses its tombstoned members before its rows are read and never widens.
    ///
    /// Cost: the scoped read is linear in the scope, the same order as the
    /// frame scan that produced the scope; an estate-wide resident scan
    /// filtered afterwards is cheaper per row but cannot return the scope's
    /// top-k without reading past every out-of-scope row ahead of it.
    func binaryLaneNearest(
        store: VectorStore, handle: EstateHandle, probe: Engram, modelID: String, limit: Int,
        metric: DenseMetric, scope: Set<String>?
    ) async throws -> [VectorMatch] {
        let live = liveContentFilter(for: handle)
        guard let scope else {
            return try await live.nearest(in: store, probe: probe, modelID: modelID, limit: limit, metric: metric)
        }
        guard limit > 0, !scope.isEmpty else { return [] }
        let liveScope = try await live.live(scope: scope)
        guard !liveScope.isEmpty else { return [] }
        let payloads = try await store.vectors(forItemIDs: liveScope.sorted(), modelID: modelID, vectorIndex: 0)
        return Self.scopedBinaryNearest(probe: probe, payloads: payloads, modelID: modelID, metric: metric, limit: limit)
    }
}
