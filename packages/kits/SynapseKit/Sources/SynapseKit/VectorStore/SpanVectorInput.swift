/// One span to persist through `VectorStore.writeSpanVectors`.
///
/// `int8` and `scale` come straight from `Int8Vec.quantize` over the
/// encoder's L2-normalised span vector. `startWord`/`endWord` are the
/// half-open word bounds `[startWord, endWord)` of the span in the
/// product's word split, kept so the composer can render the evidence
/// snippet without re-spanning. `contentVersion` is the drawer's
/// FNV-1a64 of the drawer content at encode time; a later content write changes it, which
/// is how a stale span set is recognised.
public struct SpanVectorInput: Sendable, Equatable {
    /// Span index within the item (0-based, in span order). Stored as
    /// `vector_index`; unique within one write.
    public let index: UInt32
    /// Quantised coefficients, exactly `dim` entries.
    public let int8: [Int8]
    /// Per-vector dequantisation scale (`Int8Vec.quantize` output).
    public let scale: Float
    /// First word of the span (inclusive).
    public let startWord: Int
    /// End word of the span (exclusive).
    public let endWord: Int
    /// The FNV-1a64 content version of the drawer the span was cut from.
    public let contentVersion: String

    public init(index: UInt32, int8: [Int8], scale: Float,
                startWord: Int, endWord: Int, contentVersion: String) {
        self.index = index
        self.int8 = int8
        self.scale = scale
        self.startWord = startWord
        self.endWord = endWord
        self.contentVersion = contentVersion
    }
}
