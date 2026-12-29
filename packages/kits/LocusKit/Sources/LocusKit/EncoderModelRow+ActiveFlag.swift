// EncoderModelRow+ActiveFlag.swift
//
// The active bit of `EncoderModelRow.stateBitmap`, its Bool accessor, and the
// init that carries a stored `stateBitmap` whole.

extension EncoderModelRow {
    /// Bit 0 of `stateBitmap`: this row is the configured model on this device.
    public static let activeFlag: Int64 = 1 << 0

    /// Whether bit 0 (`activeFlag`) of `stateBitmap` is set.
    public var isActive: Bool { stateBitmap & Self.activeFlag != 0 }

    /// A row carrying the full stored `stateBitmap` (the decoder's path).
    init(modelID: String, modelVersion: String, dim: Int,
         queryPrefix: String, docPrefix: String, pooling: Pooling,
         tokenizerHash: String, windowWords: Int, overlapDivisor: Int,
         maxSpans: Int, maxSequence: Int, stateBitmap: Int64) {
        self.modelID = modelID
        self.modelVersion = modelVersion
        self.dim = dim
        self.queryPrefix = queryPrefix
        self.docPrefix = docPrefix
        self.pooling = pooling
        self.tokenizerHash = tokenizerHash
        self.windowWords = windowWords
        self.overlapDivisor = overlapDivisor
        self.maxSpans = maxSpans
        self.maxSequence = maxSequence
        self.stateBitmap = stateBitmap
    }
}
