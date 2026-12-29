import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    /// Counts sensitivity-default exclusions over LocusKit's persisted candidate
    /// set for callers that supply an already-bounded candidate collection.
    /// `now` seeds the estate clock only when the KG store is first built.
    func sensitivityWithheldCount(
        for frame: RecallFrame,
        handle: EstateHandle,
        candidates: [Drawer],
        now: Date
    ) async -> Int {
        do {
            let store = try await ensureKGStore(for: handle, now: now)
            let nodeNames = try await store.resolveNodeNames(
                parentNodeIds: Array(Set(candidates.map(\.parentNodeId))))
            let evaluation = try await BitmapEvaluator.evaluateResult(
                frame: frame, drawers: candidates, store: store, nodeNames: nodeNames
            )
            return evaluation.withheldBySensitivity
        } catch {
            return 0
        }
    }
}
