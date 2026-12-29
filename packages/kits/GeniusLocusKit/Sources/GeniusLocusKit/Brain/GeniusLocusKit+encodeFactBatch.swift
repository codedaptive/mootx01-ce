import CorpusKit
import LocusKit

extension GeniusLocusKit {

    /// The batch step of `encodeFactVectors`: both halves of every fact in
    /// `facts`, in fact order, from ONE `encodeSpans` call (ADR-028 E1).
    /// Returns nil when that call fails or returns the wrong count, so the
    /// caller encodes each fact on its own. A lane-fatal error
    /// (`SpanEncoderLaneFault`) is rethrown instead: the lane is dead, and a
    /// per-fact call would only reach the dead model again.
    func encodeFactBatch(_ facts: [KGFact], encoder: any SpanEncoder) async throws -> [[Float]]? {
        let allTexts = facts.flatMap { FactVectorHalves.texts(of: $0) }
        do {
            let vectors = try await encoder.encodeSpans(allTexts)
            guard vectors.count == allTexts.count else {
                GLKLog.kit.warning("factVectors: batch encoder returned \(vectors.count, privacy: .public) vectors for \(allTexts.count, privacy: .public) halves — encoding per fact")
                return nil
            }
            return vectors
        } catch where SpanEncoderLaneFault.isLaneFatal(error) {
            GLKLog.kit.warning("factVectors: batch encode failed (\(error, privacy: .public)) — lane off, facts left owed")
            throw error
        } catch {
            GLKLog.kit.warning("factVectors: batch encode failed (\(error, privacy: .public)) — encoding per fact")
            return nil
        }
    }
}
