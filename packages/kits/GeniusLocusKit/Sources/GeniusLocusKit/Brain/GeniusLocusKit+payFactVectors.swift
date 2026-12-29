import CorpusKit
import Foundation
import LocusKit
import SynapseKit

extension GeniusLocusKit {

    /// - Returns: false when the pass must end before the next fact.
    func payFactVectors(
        _ handle: EstateHandle,
        estate: LocusKit.Estate,
        fact: KGFact,
        vectors: Result<[[Float]], any Error>,
        spec: EncoderModelSpec,
        store: VectorStore,
        now: Date,
        stillOpen: () -> Bool,
        tally: inout (encoded: Int, failed: Int, lastAttemptedID: String?)
    ) async -> Bool {
        switch vectors {
        case .failure(let error):
            tally.failed += 1
            tally.lastAttemptedID = fact.id
            GLKLog.kit.warning("factVectors: fact=\(fact.id, privacy: .public) error: \(error, privacy: .public)")
            return true
        case .success(let vectors):
            if Task.isCancelled || !stillOpen() { return false }
            tally.lastAttemptedID = fact.id
            return await writeFactVectors(
                handle, estate: estate, fact: fact, vectors: vectors, spec: spec, store: store,
                now: now, stillOpen: stillOpen, tally: &tally)
        }
    }
}
