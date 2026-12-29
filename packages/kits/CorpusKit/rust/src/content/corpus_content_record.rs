// corpus_content_record.rs: `CorpusContentRecord`, one canonical content row.

use super::CorpusContentId;

/// One canonical content row as the engine consumes it.
///
/// # Two-text design — dual-text indexing capability
///
/// A content provider may optionally supply a `dense_composition_text` per
/// content ID that is distinct from the verbatim lexical `text`:
///
///   - `text`                    — The verbatim canonical text. Used for
///                                 BM25/lexical indexing (keyword tokenisation)
///                                 and as the returned/ranked payload. Never
///                                 changes for a given (id, revision, digest).
///   - `dense_composition_text`  — Optional text used to compose the dense
///                                 float vector lane. `None` means "use `text`"
///                                 — the default, so existing consumers see zero
///                                 behavior change. When `Some`, the dense lane
///                                 vectors are composed from this text while
///                                 BM25 continues to index `text` plus the supplement.
///
/// Recomposability rule: any vector produced by the engine must be exactly
/// recomposable from persisted/reachable canonical text. In standalone mode
/// `dense_composition_text` is stored in `corpus_documents.dense_text` (NULL
/// when `None`). In attached mode the source adapter supplies it at
/// record-resolution time from a dense-composition store above CorpusKit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusContentRecord {
    pub id: CorpusContentId,
    /// Monotonic per-ID revision, starting at 1. A changed text bumps the
    /// revision; re-putting identical text does not.
    pub revision: i64,
    /// `content_digest(text)` — the change-detection anchor.
    pub digest: String,
    /// The verbatim canonical text, resolved BY ID at work time. Used for
    /// BM25 keyword tokenisation and as the returned ranked payload. Never
    /// rides a queue payload or change feed.
    pub text: String,
    /// The record's filed date from its source, in epoch milliseconds. Every
    /// vector row the engine writes for this record is filed at this value,
    /// never at the instant a reindex, backfill or drain runs. A source that
    /// cannot supply a filed date supplies the content's capture time.
    pub filed_at_millis: i64,
    /// Optional dense-composition text for the vector lanes. `None` means
    /// embed the verbatim `text` (never the ssc_facts supplement) — the default
    /// for all consumers that do not supply a separate dense representation.
    pub dense_composition_text: Option<String>,
    /// SSC facts from `drawers.ssc_facts`. A bare comma-separated
    /// pair list (e.g. `"entity: louvre, place: paris"`) appended to the BM25
    /// document via `ssc_facts::lexical_supplement`. `None` = no facts computed yet.
    pub ssc_facts: Option<String>,
}

impl CorpusContentRecord {
    /// The text the engine embeds for both vector lanes.
    /// Returns `dense_composition_text` when set, falls back to the verbatim `text`.
    pub fn effective_dense_text(&self) -> &str {
        self.dense_composition_text.as_deref().unwrap_or(&self.text)
    }
}
