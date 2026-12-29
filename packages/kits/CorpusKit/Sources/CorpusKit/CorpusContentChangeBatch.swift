// CorpusContentChangeBatch.swift
//
// One stable, cursor-resumable page of the content change feed.

/// One page of the change feed. `nextCursor` resumes enumeration exactly
/// after the last change in `changes`; a page is stable — re-reading the
/// same cursor returns the same changes in the same order.
public struct CorpusContentChangeBatch: Sendable, Equatable {
    public let changes: [CorpusContentChange]
    /// Opaque resume cursor. Present iff `changes` is non-empty; pass it
    /// to the next `changes(since:limit:)` call. A nil `since` starts from
    /// the beginning of the feed.
    public let nextCursor: String?

    public init(changes: [CorpusContentChange], nextCursor: String?) {
        self.changes = changes
        self.nextCursor = nextCursor
    }

    public static let empty = CorpusContentChangeBatch(changes: [], nextCursor: nil)
}
