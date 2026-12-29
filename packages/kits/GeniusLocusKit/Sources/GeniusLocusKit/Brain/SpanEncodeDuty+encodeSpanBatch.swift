import CorpusKit

extension SpanEncodeDuty {

    static func encodeSpanBatch(_ allTexts: [String], encoder: any SpanEncoder) async throws -> [[Float]]? {
        guard !allTexts.isEmpty else { return nil }
        do {
            let vectors = try await encoder.encodeSpans(allTexts)
            guard vectors.count == allTexts.count else {
                GLKLog.kit.warning("spanEncode: batch encoder returned \(vectors.count, privacy: .public) vectors for \(allTexts.count, privacy: .public) spans — encoding per drawer")
                return nil
            }
            return vectors
        } catch where SpanEncoderLaneFault.isLaneFatal(error) {
            GLKLog.kit.warning("spanEncode: batch encode failed (\(error, privacy: .public)) — lane off, drawers left owed")
            throw error
        } catch {
            GLKLog.kit.warning("spanEncode: batch encode failed (\(error, privacy: .public)) — encoding per drawer")
            return nil
        }
    }
}
