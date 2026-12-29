import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SynapseKit

extension SpanEncodeDuty {
    // MARK: - Span planning

    /// The span plan for one drawer: the word bounds of each span and the
    /// text the encoder sees for it. `nil` when the content has no words or
    /// yields no spans.
    static func spanPlan(
        content: String,
        spec: EncoderModelSpec
    ) -> (bounds: [(start: Int, end: Int)], texts: [String])? {
        let wordList = Spanner.words(content)
        guard !wordList.isEmpty else { return nil }

        let bounds = Spanner.spans(
            wordCount: wordList.count,
            windowWords: spec.windowWords,
            overlapDivisor: spec.overlapDivisor,
            maxSpans: spec.maxSpans)
        guard !bounds.isEmpty else { return nil }

        // The encoder applies the model's document prefix itself (contract
        // sheet §7: prefixes belong to the contract layer, never to callers).
        let texts = bounds.map { wordList[$0.start..<$0.end].joined(separator: " ") }
        return (bounds, texts)
    }

    /// The span rows for one drawer from its plan and the vectors the encoder
    /// returned for it, quantized to int8.
    static func spanInputs(
        content: String,
        bounds: [(start: Int, end: Int)],
        vectors: [[Float]]
    ) -> [SpanVectorInput] {
        // Existing rows use FNV-1a 64-bit over UTF-8 content bytes.
        let contentVersion = SpanContentVersion.fnv1a64(content)
        return zip(bounds.enumerated(), vectors).map { (enumBounds, fv) in
            let (idx, span) = enumBounds
            let (q, scale) = Int8Vec.quantize(fv)
            return SpanVectorInput(
                index: UInt32(idx),
                int8: q,
                scale: scale,
                startWord: span.start,
                endWord: span.end,
                contentVersion: contentVersion)
        }
    }
}
