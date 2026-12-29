// document_store.rs: the module index of the standalone canonical document store.
//! The standalone canonical document store.
//!
//! In standalone mode CorpusKit is a complete RAG database that OWNS its
//! canonical documents: `corpus_documents` (the ONLY place standalone
//! CorpusKit persists verbatim text) plus the `corpus_content_changes`
//! journal backing the cursor contract (identity/revision/digest rows,
//! never text). Neither table exists in attached mode.

mod change_kinds;
mod corpus_content_source;
mod corpus_content_store;
mod corpus_document_store;
mod journal;
mod put_with_dense_text;

use change_kinds::{CHANGE_KIND_REMOVE, CHANGE_KIND_UPSERT};
pub use corpus_document_store::CorpusDocumentStore;
