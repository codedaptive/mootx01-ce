import EngramLib
import LocusKit

/// A compiled query sketch derived from a `GLKRecallRequest`.
///
/// `latticeAnchor` is derived once, here, by `QueryLatticeAnchor.derive(from:)`,
/// and surfaced to callers via `GLKRecallResult.queryLatticeAnchor`. CognitionKit
/// reads that anchor from the result rather than re-deriving it from the query text.
///
/// The sketch extracts `queryText` from the request and, when a `Corpus` is
/// available for the estate, pre-embeds it into `queryEngram` for the vector lane.
/// `queryTokens` is derived from `queryText` but not consumed by `RecallDirector`:
/// the BM25 lane passes `queryText` to `Corpus.bm25TopKBySource(query:queryText, ...)`.
///
/// `queryEngram` is nil when no query text is present or when embedding fails;
/// the vector lane treats a nil engram as an empty candidate set and continues
/// without throwing.
///
/// A nil `queryFingerprint` means Lane B contributes zero candidates — not a penalty.
/// This is the dark-lane safety invariant: undistilled drawers (absent from the
/// lane) are never penalised relative to drawers that have lane entries.
struct RecallQuerySketch: Sendable {
    /// The LocusKit filter chain from the original request.
    let frame: LocusKit.RecallFrame
    /// Convenience alias for `frame.filterChain`.
    let bitmapPredicates: [LocusKit.Filter]
    /// Free-text query string, or nil if the request has no text component.
    let queryText: String?
    /// BM25 keyword tokens derived from `queryText`.
    ///
    /// Uses the same ASCII-lowercased whitespace and punctuation split, minimum
    /// length 2, as `Corpus.bm25TopKBySource` (`CorpusDefaultTokenizer.keywordTokens`),
    /// so token lookup keys are compatible with the BM25Index posting lists.
    /// Empty when `queryText` is nil or blank.
    let queryTokens: [String]
    /// Pre-embedded `Engram` for Hamming nearest-neighbour search over the
    /// RI binary lane ("random-indexing-v1", Lane A), or nil.
    let queryEngram: Engram?
    /// Structural fingerprint probe for the distillation-features lane
    /// ("distillation-features-v1", Lane B), or nil.
    ///
    /// Computed by `DistillationPipeline.queryFingerprint` using the
    /// capitalization-heuristic `defaultExtractor`, the same extractor that
    /// writes Lane B entries, so stored and query fingerprints are
    /// self-consistent. nil when no structural features were found or the
    /// query text is blank.
    let queryFingerprint: Engram?
    /// The query's §8.3 lattice anchor, derived by `QueryLatticeAnchor.derive(from:)`
    /// from the request's `queryText`. nil when `queryText` is nil, blank, or
    /// unanchorable (no noun / phrase found in the FDC/QID tables).
    ///
    /// Set by both `compileSketch` paths (corpus and no-corpus), so the anchor is
    /// derived exactly once.
    let latticeAnchor: QueryLatticeAnchor.Anchor?
}
