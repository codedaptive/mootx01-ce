//! Generation-scoped wing PPMI. GeniusLocusKit creates the payload table; each
//! store opens the payload declaration on its own storage instance before its
//! first payload read or write, and remembers a successful open for the instance.
use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
use persistence_kit::Storage;
use std::sync::{Arc, OnceLock};

mod checkpoint;
mod fold_batch;
mod fold_mutations;
mod mark_dirty;
mod pair_rollback;
mod reads;
mod rebuild;
mod store_core;
mod store_seams;
mod stored_reference;
mod support;
mod wing_lexicon_build_report;
mod wing_lexicon_change;
mod wing_lexicon_document;
mod wing_lexicon_error;
mod wing_lexicon_neighbour;
mod wing_lexicon_read;

pub use wing_lexicon_build_report::WingLexiconBuildReport;
pub use wing_lexicon_change::WingLexiconChange;
pub use wing_lexicon_document::WingLexiconDocument;
pub use wing_lexicon_error::WingLexiconError;
pub use wing_lexicon_neighbour::WingLexiconNeighbour;
pub use wing_lexicon_read::WingLexiconRead;

/// Scoped PPMI ownership. Counts use the existing TEXT-keyed provider counts
/// and reference tables; currentness is a single counts checkpoint row.
/// GeniusLocusKit creates the scoped payload table (`payload_schema_declaration`);
/// each store opens that declaration on its own storage instance with
/// `open_existing` before its first payload read or write, and reports a payload
/// table that is absent or incomplete as `WingLexiconError::Unavailable`. A
/// successful registration is remembered for the store instance and later
/// payload reads and writes skip the open; concurrent first callers may each
/// run it, and the open is idempotent.
pub struct WingLexiconStore {
    storage: Arc<dyn Storage>,
    counts: CorpusProviderCountsStore,
    /// Filled after the first successful open of `payload_schema_declaration`
    /// on `storage`; a refused open leaves it empty, so the next payload access
    /// tries again. Held in memory for this instance only: a declaration
    /// registers per storage instance, so a new store (or a new storage
    /// instance) opens it again.
    payload_declared: OnceLock<()>,
}
