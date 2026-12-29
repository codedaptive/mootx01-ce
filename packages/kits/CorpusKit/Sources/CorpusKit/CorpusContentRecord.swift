// CorpusContentRecord.swift
//
// One canonical content row as the engine consumes it.

import Foundation

/// One canonical content row as the engine consumes it.
///
/// ## Two-text design — dual-text indexing capability
///
/// A content provider may optionally supply a DENSE-COMPOSITION TEXT per
/// content ID that is distinct from the verbatim lexical text:
///
///   - `text`                  — The verbatim canonical text. Used for BM25/
///                               lexical indexing (keyword tokenisation) and as
///                               the returned/ranked payload. Never changes for
///                               a given (id, revision, digest).
///   - `denseCompositionText`  — Optional text used to compose the dense float
///                               vector lane. nil means "use `text`" — the
///                               default, so existing consumers see zero
///                               behavior change. When non-nil the dense lane
///                               vectors are composed from THIS text while BM25
///                               continues to index `text` plus the supplement.
///
/// Recomposability rule: any vector produced by the engine must be exactly
/// recomposable from persisted/reachable canonical text. In standalone mode
/// `denseCompositionText` is stored in `corpus_documents.dense_text` (NULL =
/// same as lexical). In attached mode the source adapter supplies it at
/// record-resolution time from a dense-composition store above CorpusKit. Either way the engine
/// never needs to keep a separate in-memory copy — it resolves the record,
/// calls `effectiveDenseText`, and embeds.
public struct CorpusContentRecord: Sendable, Equatable {
    public let id: CorpusContentID
    /// Monotonic per-ID revision, starting at 1. A changed text bumps the
    /// revision; re-putting identical text does not.
    public let revision: Int64
    /// `CorpusContentDigest.digest(text)` — the change-detection anchor.
    public let digest: String
    /// The verbatim canonical text, resolved BY ID at work time. Used for
    /// BM25 keyword tokenisation and as the returned ranked payload. Never
    /// rides a queue payload or change feed.
    public let text: String
    /// The record's filed date, from its source: the date every vector the
    /// engine writes for this record is filed at (`vectors.filed_at`), so a
    /// reindex, retrain or drain that re-embeds the record keeps its date and
    /// recency ranks records by their own dates. A source that cannot supply
    /// one supplies the content's capture time, never the write instant of a
    /// reindex. Standalone: `corpus_documents.created_at`, set by the first
    /// put and kept by every later one.
    public let filedAt: Date
    /// Optional dense-composition text for the vector lanes. nil means embed
    /// the verbatim `text` (never the ssc_facts supplement) — the default for
    /// all consumers that do not supply a separate dense representation.
    public let denseCompositionText: String?
    /// SSC facts from `drawers.ssc_facts` (schema 19). A bare comma-separated
    /// pair list (e.g. `"entity: louvre, place: paris"`) appended to the BM25
    /// document via `SSCFacts.lexicalSupplement(_:)`. nil means no facts computed
    /// yet — the BM25 supplement contributes nothing.
    public let sscFacts: String?

    /// The text the engine embeds for both vector lanes.
    /// Returns `denseCompositionText` when set, falls back to the verbatim `text`.
    public var effectiveDenseText: String { denseCompositionText ?? text }

    /// The text a whole-content record's BM25 document is tokenised from: the
    /// verbatim `text` plus the `sscFacts` supplement
    /// (`SSCFacts.lexicalSupplement`, CORPUSKIT_INTERFACE § ssc_facts). The
    /// supplement affects keyword tokenisation only; the payload stays the
    /// verbatim `text`. Every keyword writer composes the text here: the
    /// per-record path (`replaceUnits`), the drain and the bulk reindex
    /// (`embedQueueRecords`), and the keyword-only reindex
    /// (`CorpusContentEngine.reindexKeywords`).
    public var lexicalIndexText: String { text + SSCFacts.lexicalSupplement(sscFacts) }

    /// Creates a content record.
    ///
    /// `filedAt` is required: it is the content's filed date, supplied by the
    /// content source, and every vector the engine derives from the record is
    /// filed at it (`vectors.filed_at`), never at the instant of the pass that
    /// writes the vector.
    public init(
        id: CorpusContentID, revision: Int64, digest: String, text: String,
        filedAt: Date,
        denseCompositionText: String? = nil,
        sscFacts: String? = nil
    ) {
        self.id = id
        self.revision = revision
        self.digest = digest
        self.text = text
        self.filedAt = filedAt
        self.denseCompositionText = denseCompositionText
        self.sscFacts = sscFacts
    }
}
