import CorpusKit
import Foundation
import LocusKit
import SynapseKit

extension GeniusLocusKit {

    func writeFactVectors(
        _ handle: EstateHandle,
        estate: LocusKit.Estate,
        fact: KGFact,
        vectors: [[Float]],
        spec: EncoderModelSpec,
        store: VectorStore,
        now: Date,
        stillOpen: () -> Bool,
        tally: inout (encoded: Int, failed: Int, lastAttemptedID: String?)
    ) async -> Bool {
        do {
            try await store.writeSpanVectors(
                itemID: fact.id,
                modelID: spec.modelID,
                modelVersion: spec.modelVersion,
                spans: FactVectorHalves.inputs(for: fact, vectors: vectors),
                filedAt: now)
            // The row write is an await: a close during it leaves the
            // bit clear, so the fact stays owed.
            guard stillOpen() else { return false }
            _ = try await estate.setFactVectorsIndexed(factID: fact.id, indexed: true)
            tally.encoded += 1
        } catch {
            tally.failed += 1
            GLKLog.kit.warning("factVectors: fact=\(fact.id, privacy: .public) error: \(error, privacy: .public)")
            return true
        }
        // The bit write is an await too: a close during it skips the
        // reclaim, which would otherwise resolve the handle to the
        // reopened estate; the sweep owns a fact retired there.
        guard stillOpen() else { return false }
        await reclaimIfRetiredAfterWrite(handle, store: store, factID: fact.id, now: now)
        return true
    }
}
