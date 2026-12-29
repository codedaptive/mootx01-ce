import CorpusKit
import LocusKit

public extension EncoderModelRow {
    /// The active `encoder_models` row that records `spec`, field for field.
    static func active(_ spec: EncoderModelSpec) -> EncoderModelRow {
        EncoderModelRow(
            modelID: spec.modelID, modelVersion: spec.modelVersion, dim: spec.dim,
            queryPrefix: spec.queryPrefix, docPrefix: spec.docPrefix,
            pooling: spec.pooling == .cls ? .cls : .mean, tokenizerHash: spec.tokenizerHash,
            windowWords: spec.windowWords, overlapDivisor: spec.overlapDivisor,
            maxSpans: spec.maxSpans, maxSequence: spec.maxSequence, isActive: true)
    }
}
