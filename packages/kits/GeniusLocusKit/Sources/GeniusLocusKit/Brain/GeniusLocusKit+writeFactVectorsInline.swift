import Foundation
import CorpusKit
import LocusKit
import SubstrateKernel
import SubstrateTypes
import SynapseKit

extension GeniusLocusKit {
    /// Encode and write `fact`'s two vectors inline at filing, then set its
    /// bit 14. Runs only when the estate has a live recall-lane span encoder
    /// and a vector store; otherwise (no encoder, or the lane is dead) the
    /// fact simply owes its vectors. Never throws: filing never fails because
    /// of vectors, so an encode or write error is logged and the fact stays
    /// owed for the duty to pay; a lane-fatal encode error also turns the
    /// lane off (`watchedSpanEncoder`).
    func writeFactVectorsInline(_ handle: EstateHandle, fact: KGFact, now: Date) async {
        // Inside a deferral (a bulk import's relationship pass) the fact keeps
        // its debt; the outermost `endDeferredFactVectors` pays it in batches.
        guard (factVectorDeferrals[handle] ?? 0) == 0 else { return }
        // The open this write belongs to, read before the first await.
        let openGeneration = derivedRebuildGenerations[handle]
        guard let store = vectorStores[handle],
              let live = await spanEncoder(for: handle, lane: .recall, now: now) else { return }
        let encoder = watchedSpanEncoder(live, for: handle, openGeneration: openGeneration)
        do {
            let vectors = try await encoder.encodeSpans(FactVectorHalves.texts(of: fact))
            guard vectors.count == 2 else {
                GLKLog.kit.warning("factVectors: encoder returned \(vectors.count, privacy: .public) vectors for 2 halves of fact=\(fact.id, privacy: .public) — left owed")
                return
            }
            try await store.writeSpanVectors(
                itemID: fact.id,
                modelID: encoder.spec.modelID,
                modelVersion: encoder.spec.modelVersion,
                spans: FactVectorHalves.inputs(for: fact, vectors: vectors),
                filedAt: now)
            _ = try await estate(for: handle).setFactVectorsIndexed(factID: fact.id, indexed: true)
        } catch {
            GLKLog.kit.warning("factVectors: inline encode of fact=\(fact.id, privacy: .public) failed (\(error, privacy: .public)) — left owed")
            return
        }
        await reclaimIfRetiredAfterWrite(handle, store: store, factID: fact.id, now: now)
    }
}
