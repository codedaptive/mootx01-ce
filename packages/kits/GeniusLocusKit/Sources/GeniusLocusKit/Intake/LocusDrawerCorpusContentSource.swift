// LocusDrawerCorpusContentSource.swift
//
// The GLK-owned LocusKit-backed content source
//
// COMPOSITION RULE: `CorpusContentSource` is declared by CorpusKit; GLK
// owns this adapter; LocusKit never imports CorpusKit. The adapter
// resolves canonical content — LocusKit Drawers — into the content
// boundary the one indexing engine consumes. The canonical public
// identity is `Drawer.id`, verbatim; the engine keys every derived row by
// it, so recall hydrates Drawers directly with no translation join.
//
// REVISION SEMANTICS: a Drawer's `content` is immutable for its ID —
// revisions of known content are NEW drawers linked by `lineageID`
// (LocusKit § 5.10). Every live drawer therefore reports revision 1, and
// the digest (lowercase SHA-256 over the verbatim content) is the
// change-detection anchor. A withdrawn/expunged drawer stops resolving,
// which the engine treats as removal.
//
// The CHANGE FEED is not served here: GLK pushes Drawer change references
// (`ContentIndexJob`) onto the engine's encode queue at the capture and
// withdraw verbs — the estate's own verbs ARE the change stream. The feed
// surface returns empty; rebuilds stream `activeContentIDs()` +
// `record(for:)` in that read's deterministic training order instead.
//
// INDEX COMPOSITION (schema 19): both lanes index the verbatim `content`.
// The lexical lane's BM25 document is `content` plus the SSC facts
// supplement the engine derives from `drawers.ssc_facts`
// (`SSCFacts.lexicalSupplement`); the dense lane reads the same verbatim
// text through `CorpusContentRecord.effectiveDenseText`. This is the one
// composition every estate indexes.
//
// The training-order reads (`activeContentIDs()` and
// `activeContentIDs(limit:)`) sit beside this file in
// `LocusDrawerCorpusContentSource+activeContentIDs.swift`.

import CorpusKit
import Foundation
import LocusKit

/// LocusKit-Drawer-backed `CorpusContentSource` for one open estate.
public struct LocusDrawerCorpusContentSource: CorpusContentSource {

    internal let estate: Estate

    public init(estate: Estate) {
        self.estate = estate
    }

    /// Create the source for one open estate without exposing GLK's
    /// internal raw-estate accessor outside the GeniusLocusKit module.
    package init(kit: GeniusLocusKit, handle: EstateHandle) async throws {
        self.estate = try await kit.estate(for: handle)
    }

    /// Resolve the CURRENT canonical record for a Drawer ID. Empty-content
    /// and non-resolving drawers return nil (nothing to index; the engine
    /// clears derived state for a previously-indexed ID that stops
    /// resolving).
    ///
    /// The record carries the verbatim `content` as `text`, no separate
    /// dense composition (the dense lane falls back to `text` through
    /// `effectiveDenseText`), and the drawer's `ssc_facts` column value for
    /// the engine's BM25 supplement. Its `filedAt` is the drawer's filed date,
    /// so derived vectors retain the source date. The digest keys on the
    /// verbatim text.
    public func record(for id: CorpusContentID) async throws -> CorpusContentRecord? {
        guard let drawer = try await estate.getDrawers(ids: [id]).first else { return nil }
        return Self.contentRecord(of: drawer)
    }

    /// One indexed `IN` read per chunk of ids (`Estate.getDrawers(ids:)`),
    /// never one drawer query per id: the room-topic cohort and the corpus
    /// encode resolve thousands of ids per call. Same records as
    /// `record(for:)` per id.
    public func records(for ids: [CorpusContentID]) async throws -> [CorpusContentID: CorpusContentRecord] {
        var result: [CorpusContentID: CorpusContentRecord] = [:]
        for drawer in try await estate.getDrawers(ids: ids) {
            if let record = Self.contentRecord(of: drawer) { result[record.id] = record }
        }
        return result
    }

    /// The content record of one drawer row, or nil when the row is not
    /// indexable content (empty, or a dataset handle). The single-id and the
    /// batched read share this, and so does `GeniusLocusKit.cohortRecords`
    /// for an attached engine's rows already read, so all three answer the
    /// same record for a row.
    static func contentRecord(of drawer: Drawer) -> CorpusContentRecord? {
        guard !drawer.content.isEmpty,
              drawer.contentKind != .dataset,
              drawer.embeddingModelID != datasetHandleEmbeddingModelID else {
            return nil
        }
        return CorpusContentRecord(
            id: drawer.id,
            revision: 1,
            digest: CorpusContentDigest.digest(drawer.content),
            text: drawer.content,
            filedAt: drawer.filedAt,
            denseCompositionText: nil,
            // The engine appends `SSCFacts.lexicalSupplement(sscFacts)` to the
            // BM25 document; the column is written by the enrichment stage
            // before the drawer is indexed (contract sheet §6).
            sscFacts: drawer.sscFacts)
    }

    /// The estate verbs are the change stream — the polling feed is empty.
    public func changes(
        since cursor: String?, limit: Int
    ) async throws -> CorpusContentChangeBatch {
        .empty
    }
}
