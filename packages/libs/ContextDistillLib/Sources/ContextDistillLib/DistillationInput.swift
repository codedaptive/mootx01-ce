/// The two source fields that every converter variant receives.
///
/// Extracted from each estate record before conversion. ``original`` is the raw
/// source text passed to ``ContextShape.classify``. ``enrichmentTrailer`` is the
/// grammar-v1 enrichment suffix (may be empty).
public struct DistillationInput: Sendable, Equatable {

    /// Raw source text of the estate record.
    public var original: String

    /// Exact grammar-v1 enrichment trailer stripped from the stored p2.3
    /// rendering, or an empty string when no trailer is present.
    ///
    /// Mirrors the ``enrichment_trailer`` field written to JSONL output rows.
    public var enrichmentTrailer: String

    /// Creates a new distillation input.
    ///
    /// - Parameters:
    ///   - original: The raw source text.
    ///   - enrichmentTrailer: The grammar-v1 trailer, or `""` if absent.
    public init(original: String, enrichmentTrailer: String = "") {
        self.original = original
        self.enrichmentTrailer = enrichmentTrailer
    }
}
