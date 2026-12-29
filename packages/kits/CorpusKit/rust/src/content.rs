//! Canonical content boundary: the rows the indexing engine consumes and the traits that serve them.
//!
//! The common indexing engine consumes CONTENT — identified rows with a
//! revision and digest — never storage. In standalone mode CorpusKit's own
//! `CorpusDocumentStore` owns the canonical rows (`corpus_documents`); in
//! attached mode GLK's LocusKit-backed adapter resolves the same surface
//! from Drawers and the canonical public identity is the Drawer ID.
//!
//! An upsert is idempotent on (id, revision, digest, index_version). The
//! worker loads the current record BY ID at work time, rejects a
//! revision/digest mismatch without advancing its checkpoint, replaces the
//! canonical ID's derived state, then advances `corpus_index_state`.
//! Content never rides queues or change batches — only identity, revision,
//! digest, and cursor.

mod content_digest;
mod content_digest_bytes;
mod corpus_content_change;
mod corpus_content_change_batch;
mod corpus_content_id;
mod corpus_content_record;
mod corpus_content_source;
mod corpus_content_store;

pub use content_digest::content_digest;
pub use content_digest_bytes::content_digest_bytes;
pub use corpus_content_change::CorpusContentChange;
pub use corpus_content_change_batch::CorpusContentChangeBatch;
pub use corpus_content_id::CorpusContentId;
pub use corpus_content_record::CorpusContentRecord;
pub use corpus_content_source::CorpusContentSource;
pub use corpus_content_store::CorpusContentStore;

#[cfg(test)]
mod tests;
