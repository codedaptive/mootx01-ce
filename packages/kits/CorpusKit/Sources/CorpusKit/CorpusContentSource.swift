// CorpusContentSource.swift
//
// The canonical content boundary.
//
// The common indexing engine consumes CONTENT — identified rows with a
// revision and digest — never storage. In standalone mode CorpusKit's own
// `CorpusDocumentStore` owns the canonical rows (`corpus_documents`); in
// attached mode GLK's LocusKit-backed adapter resolves the same surface
// from Drawers and the canonical public identity is `Drawer.id`. Either
// way the engine sees exactly these values:
//
//   - `CorpusContentRecord(id, revision, digest, text, filedAt)`;
//   - `CorpusContentChange.upsert(id, revision, digest)` /
//     `.remove(id, revision)`; and
//   - a stable, cursor-based `CorpusContentChangeBatch`.
//
// An upsert is idempotent on (id, revision, digest, indexVersion). The
// worker loads the current record BY ID at work time, rejects a
// revision/digest mismatch without advancing its checkpoint, replaces the
// canonical ID's derived state, then advances `corpus_index_state`
// (identity and indexing contract). Content never rides queues or change
// batches — only identity, revision, digest, and cursor.

import Foundation

/// The read surface the indexing engine consumes — declared by CorpusKit,
/// implemented by the standalone `CorpusDocumentStore` and by GLK's
/// LocusKit-backed adapter (composition: GLK owns the adapter; LocusKit
/// never imports CorpusKit).
public protocol CorpusContentSource: Sendable {
    /// Resolve the CURRENT record for `id`, or nil when the ID does not
    /// resolve to live content. Workers call this at work time so a stale
    /// job can never overwrite a newer revision.
    func record(for id: CorpusContentID) async throws -> CorpusContentRecord?

    /// Batch-resolve CURRENT records for a set of IDs. Returned dictionary
    /// contains only IDs that resolve to live content; absent IDs are
    /// omitted (not nil-valued). Default implementation falls back to N
    /// serial `record(for:)` calls; conformers may override with a single
    /// WHERE…IN query for better performance.
    func records(for ids: [CorpusContentID]) async throws -> [CorpusContentID: CorpusContentRecord]

    /// Enumerate content changes after `cursor` (nil = from the start), at
    /// most `limit` entries, in stable feed order.
    func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch

    /// Every live content ID, in an order the conformer defines and keeps
    /// deterministic: the same live set gives the same sequence on every
    /// call. Rebuilds stream in this order; a caller that needs ID order
    /// sorts the result itself.
    ///
    /// Shipping conformers:
    /// - `CorpusDocumentStore`: ascending ID order (`String` comparison).
    /// - GeniusLocusKit's `LocusDrawerCorpusContentSource`: training order,
    ///   `filedAt` ascending, then content by UTF-8 bytes, then id with
    ///   ASCII case folded, then id by stored bytes.
    func activeContentIDs() async throws -> [CorpusContentID]

    /// At most `limit` live IDs in the same deterministic order. Storage-backed
    /// production sources must push the limit into their query.
    func activeContentIDs(limit: Int) async throws -> [CorpusContentID]
}
