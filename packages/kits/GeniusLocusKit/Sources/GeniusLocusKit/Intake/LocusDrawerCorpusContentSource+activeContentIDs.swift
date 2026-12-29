import CorpusKit
import Foundation
import LocusKit

extension LocusDrawerCorpusContentSource {
    /// Every active Drawer ID with non-empty content in a deterministic order
    /// suitable for training. Paged so no single call materializes an
    /// unbounded drawer set.
    ///
    /// Sort key: `filedAt` ascending, then `content` by UTF-8 bytes, then
    /// `id` compared case-insensitively. UUID order alone is NOT used because
    /// drawer UUIDs are random per fresh estate: sorting by UUID produces a
    /// non-deterministic encounter order for `TermDocumentCounts`, which
    /// assigns vocabulary indices as terms are first seen across the training
    /// sequence. Non-deterministic vocabulary indices produce different model
    /// weights (RI random projections) across runs from the same corpus,
    /// causing recall scores to drift between replay runs even when the corpus
    /// and capture timestamps are bit-identical.
    ///
    /// `filedAt` is seed-derived when `MOOT_BENCH_EPOCH_NOW` is active (set to
    /// `captureDate` from the seed file), making it stable across replay runs.
    /// `content` breaks `filedAt` ties (e.g. contradiction pairs that share an
    /// event_time): it is a pure function of the corpus. It compares by UTF-8
    /// bytes, not by Swift's `String` comparison, which
    /// calls NFC and NFD spellings of one word equal. `id` breaks the rows
    /// equal on both, so the order is the same on every run; it folds ASCII
    /// case first, then compares the stored bytes, because a store can hold
    /// ids in either case.
    public func activeContentIDs() async throws -> [CorpusContentID] {
        // Collect (filedAt, content, id) tuples so the final sort uses all
        // three keys rather than the random drawer UUID alone.
        var entries: [(filedAt: Date, content: String, id: String)] = []
        var cursor: String?
        let pageSize = 2_000
        while true {
            let page = try await estate.activeDrawersAfter(id: cursor, limit: pageSize)
            if page.isEmpty { break }
            cursor = page.last?.id
            for drawer in page where !drawer.content.isEmpty
                && drawer.contentKind != .dataset
                && drawer.embeddingModelID != datasetHandleEmbeddingModelID
            {
                entries.append((drawer.filedAt, drawer.content, drawer.id))
            }
            if page.count < pageSize { break }
        }
        // filedAt ascending, then content by UTF-8 bytes, then id with ASCII
        // case folded, then id by stored bytes. The UTF-8 views are compared
        // lazily, so no string or array is built per comparison. The id fold is
        // the one LocusKit's room read applies.
        return entries.sorted {
            if $0.filedAt != $1.filedAt { return $0.filedAt < $1.filedAt }
            if !$0.content.utf8.elementsEqual($1.content.utf8) {
                return $0.content.utf8.lexicographicallyPrecedes($1.content.utf8)
            }
            let x = $0.id.utf8.lazy.map(Self.asciiLower)
            let y = $1.id.utf8.lazy.map(Self.asciiLower)
            if !x.elementsEqual(y) { return x.lexicographicallyPrecedes(y) }
            return $0.id.utf8.lexicographicallyPrecedes($1.id.utf8)
        }.map { $0.id }
    }

    /// ASCII-only lower case of one byte: non-ASCII bytes pass through unchanged,
    /// so an id folds the same way whatever characters it holds.
    private static func asciiLower(_ byte: UInt8) -> UInt8 {
        (0x41...0x5A).contains(byte) ? byte + 0x20 : byte
    }

    /// Budget probe used by retraining. The estate pushes the eligibility
    /// predicates, deterministic order, ID-only projection, and LIMIT into
    /// storage before any document body can be loaded.
    public func activeContentIDs(limit: Int) async throws -> [CorpusContentID] {
        try await estate.activeCorpusContentIDs(limit: max(0, limit))
    }
}
