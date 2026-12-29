//! The palace import of a refused update (R-205, S-38), the palace half.
//!
//! `PalaceBridge::import_palace` writes chroma drawers and knowledge-graph entities through the
//! estate's capture seams. When the state gate refuses an update to an existing lineage with the
//! typed `VerbError::DisciplineViolation`, the import must not abort. The contract under test:
//!
//! - a refused chroma window is re-run one frame at a time, as `capture_batch` batches of one;
//! - a refused frame counts in `drawers_skipped_partial_write` when its lineage already exists,
//!   and in `items_skipped` when it does not;
//! - committed frames count in `drawers_written` or `drawers_updated`;
//! - the import continues to its receipt, and the receipt carries the refused count;
//! - any other error still propagates.
//!
//! The Swift suite of the same name, `PalaceRefusedBatchTests`, pins the same behaviour.
//!
//! The palace stores are MemPalace's files, read as an external format: `palace/chroma.sqlite3`
//! (the drawer collection and its metadata rows) and `knowledge_graph.sqlite3` (entities and
//! triples). The fixtures write those layouts directly, as the unit tests in `src/palace_bridge_tests/` do.

mod support;
mod refused_updates;
mod receipt_partial_write;
mod non_typed_capture_error;
