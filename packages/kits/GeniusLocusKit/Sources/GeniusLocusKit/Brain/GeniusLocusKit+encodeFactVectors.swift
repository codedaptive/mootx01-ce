import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SubstrateTypes
import SynapseKit

extension GeniusLocusKit {
    func encodeFactVectors(
        _ handle: EstateHandle,
        estate: LocusKit.Estate,
        facts: [KGFact],
        encoder: any SpanEncoder,
        store: VectorStore,
        now: Date,
        openGeneration: UInt64?,
        gate: ForegroundGate? = nil
    ) async throws -> (encoded: Int, failed: Int, lastAttemptedID: String?, gaveWay: Bool) {
        guard !facts.isEmpty else { return (0, 0, nil, false) }
        await encoder.reattemptEngine()
        func stillOpen() -> Bool { openGeneration == nil || isSameOpen(handle, openGeneration) }
        let (halves, encodeGaveWay) = await encodeFactHalves(
            facts, encoder: encoder, gate: gate, stillOpen: stillOpen)
        var tally: (encoded: Int, failed: Int, lastAttemptedID: String?) = (0, 0, nil)
        var writeGaveWay = false
        for (offset, (fact, vectors)) in zip(facts, halves).enumerated() {
            if let gate, offset % SpanEncodeDuty.spanWriteChunkSize == 0 {
                #if DEBUG
                ForegroundGate.factWriteChunkProbe?()
                #endif
                if gate.isBusy {
                    writeGaveWay = true
                    break
                }
            }
            guard await payFactVectors(
                handle, estate: estate, fact: fact, vectors: vectors, spec: encoder.spec,
                store: store, now: now, stillOpen: stillOpen, tally: &tally) else { break }
        }
        return (tally.encoded, tally.failed, tally.lastAttemptedID, encodeGaveWay || writeGaveWay)
    }
}
