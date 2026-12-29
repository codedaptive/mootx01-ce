/// One classification window: the full label block and specials plus a slice
/// of the source, with each label's pooling span.
public struct LatticeClassifierWindow: Sendable, Equatable {
    /// Unpadded token ids, `[CLS]` first and `[SEP]` last.
    public let ids: [Int32]
    /// Per label, `<<LABEL>>` position up to the next `<<LABEL>>`. The last
    /// label's span ends at the end of the non-padding sequence, and the text
    /// features come from position 0 inside the exported graph.
    public let labelSpans: [Range<Int>]
    /// Position of `<<SEP>>`; segment id 1 from here on.
    public let separator: Int
    public init(ids: [Int32], labelSpans: [Range<Int>], separator: Int) {
        self.ids = ids; self.labelSpans = labelSpans; self.separator = separator
    }
}
