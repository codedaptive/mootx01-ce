// CursorCounters.swift
//
// DEBUG-only work counters for the inverted index's deterministic cost test.

#if DEBUG
/// Work counted across one query's cursors, for the deterministic cost test.
/// Test seam, not product API: DEBUG only.
final class CursorCounters {
    /// Block lookups (`coveringBlock` calls).
    var blockLookups = 0
    /// Block-last-id comparisons made by every block lookup (`coveringBlock`).
    var boundaryComparisons = 0
    /// Cursor moves: every `advance` and every `seek` that changes position.
    var postingSteps = 0
}
#endif
