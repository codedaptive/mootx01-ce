import CorpusKit
import LocusKit

extension GeniusLocusKit {
    func encodeFactHalves(
        _ facts: [KGFact],
        encoder: any SpanEncoder,
        gate: ForegroundGate?,
        stillOpen: () -> Bool = { true }
    ) async -> (halves: [Result<[[Float]], any Error>], gaveWay: Bool) {
        guard !facts.isEmpty else { return ([], false) }
        if gate?.isBusy == true { return ([], true) }
        let batchVectors: [[Float]]?
        do {
            batchVectors = try await encodeFactBatch(facts, encoder: encoder)
        } catch {
            return ([], false)
        }
        if let batchVectors {
            let halves = stride(from: 0, to: batchVectors.count, by: 2).map {
                Result<[[Float]], any Error>.success(Array(batchVectors[$0..<($0 + 2)]))
            }
            return (halves, false)
        }
        return await encodeEachFact(facts, encoder: encoder, gate: gate, stillOpen: stillOpen)
    }

    private func encodeEachFact(
        _ facts: [KGFact],
        encoder: any SpanEncoder,
        gate: ForegroundGate?,
        stillOpen: () -> Bool
    ) async -> (halves: [Result<[[Float]], any Error>], gaveWay: Bool) {
        var halves: [Result<[[Float]], any Error>] = []
        for (index, fact) in facts.enumerated() {
            if index % SpanEncodeDuty.spanWriteChunkSize == 0, gate?.isBusy == true {
                return (halves, true)
            }
            if index > 0, Task.isCancelled || !stillOpen() { break }
            do {
                let vectors = try await encoder.encodeSpans(FactVectorHalves.texts(of: fact))
                guard vectors.count == 2 else {
                    halves.append(.failure(EncoderError.inferenceFailed(
                        "encoder returned \(vectors.count) vectors for the 2 halves of fact \(fact.id)")))
                    continue
                }
                halves.append(.success(vectors))
            } catch {
                if Task.isCancelled || SpanEncoderLaneFault.isLaneFatal(error) { break }
                halves.append(.failure(error))
            }
        }
        return (halves, false)
    }
}
