//! Tests for the ingest-accounting declaration, marker reader, snapshot and
//! its codecs, the counts/basis caller-row seams, the local store caller-row seams
//! (configuration, coverage, index state and the generation counter), and the typed
//! maintenance guard.
//!
//! Counts and basis fixtures are real. `RealProvider` forwards the trait seam to the
//! concrete RandomIndexing and LSA providers' inherent methods, the calls the providers
//! crate's own trait impls make. Inherent methods carry no trait identity, so the test
//! copy of `TrainableEmbeddingBasis` never has to match the providers crate's copy.

mod test_constants;
mod storage_fixtures;
mod root_probe;
mod probed_storage;
mod probed_rows;
mod delete_recorder;
mod expectations;
mod real_provider;
mod real_provider_embedding;
mod real_provider_trainable;
mod provider_fixtures;
mod caller_read_assertions;
mod accounting_values;
mod checkpoint_rows;
mod work_rows;
mod schema_shape_tests;
mod marker_tests;
mod snapshot_tests;
mod counter_guard_tests;
mod codec_tests;
mod row_validation_tests;
mod counts_restore_tests;
mod basis_load_tests;
mod reset_tests;
mod pre_v4_reset_tests;
mod timestamp_text_tests;
mod public_default_semantics_tests;
mod local_store_seams;
