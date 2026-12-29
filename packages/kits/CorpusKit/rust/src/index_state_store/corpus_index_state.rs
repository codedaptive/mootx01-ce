// corpus_index_state.rs: `CorpusIndexState`, one checkpoint row, and its bitmap accessors.

use crate::content::CorpusContentId;
use crate::index_state_operational::{is_lexically_indexed, is_removed, is_shared_rows_retained};

/// One checkpoint row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpusIndexState {
    pub content_id: CorpusContentId,
    /// The content revision the derived rows currently reflect.
    pub revision: i64,
    /// The content digest the derived rows currently reflect.
    pub digest: String,
    /// The engine/index layout version the rows were produced under.
    pub index_version: i64,
    /// The last applied source cursor for feed-driven writes; None for
    /// direct indexing.
    pub applied_cursor: Option<String>,
    /// Epoch milliseconds (caller-supplied instant, never the system clock).
    pub updated_at_millis: i64,
    /// Per-row state cache bitmap (see `index_state_operational.rs`).
    /// Default 0 — no lifecycle bits, no coverage, no generation.
    pub operational_bitmap: i64,
}

impl CorpusIndexState {
    /// True when this row represents soft-deleted content.
    pub fn is_removed(&self) -> bool {
        is_removed(self.operational_bitmap)
    }

    /// True when BM25 term frequencies and a checkpoint exist for this row.
    pub fn is_lexically_indexed(&self) -> bool {
        is_lexically_indexed(self.operational_bitmap)
    }

    /// True when this tombstone's vector rows were left in a shared family and
    /// the release sweep still owes their delete (bit 16).
    pub fn is_shared_rows_retained(&self) -> bool {
        is_shared_rows_retained(self.operational_bitmap)
    }
}
