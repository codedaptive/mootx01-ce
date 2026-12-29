// Shared content characterization tests, one characterized area per child module.
//! Characterization of the 1.0 `Corpus` engine (the standalone compatibility surface).
//!
//! These tests document, as executable fact, where `Corpus` keeps a second
//! content projection that `CorpusContentEngine` does not: verbatim text
//! copies in `chunks`, unconditional `Chunker` invocation,
//! chunk-UUID identity in every recall lane (requiring the chunk→source
//! translation join). `destroy_recall_index` is ownership-scoped: it spares
//! rows other lanes wrote.
//!
//! Tests marked CURRENT-BEHAVIOR pin `Corpus` behaviour that the content
//! engine does not share; they are characterization, not contract.

mod support;

mod ingest_chunk_rows;
mod recall_index_identity;
mod destroy_recall_index;
mod inventory_baseline;
