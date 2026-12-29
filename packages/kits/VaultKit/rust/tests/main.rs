//! The VaultKit unit-group program: one test binary for the unit files in `tests/`.
//!
//! `mem_palace_adapter.rs`, `privacy_tiers.rs` and `exchange_adapter.rs` hold the file-free
//! half of their tests; the half that touches real files is in the integration program
//! (`mem_palace_adapter.rs`, `privacy_tiers.rs`, `exchange_adapter_disk.rs`).
//!
//! Each file below is a module of this program, not its own executable, so a change relinks
//! one binary. The modules share one process. The shared-process premise was verified before
//! this layout: none of the files touches process-wide state (no environment mutation, no
//! global sink), so no serial lock module is needed. `common` is declared once here; files
//! that need it reach it with `use crate::common;`.
//!
//! Run one file's tests with a name filter, e.g. `CARGO_TEST_ARGS="--test main privacy_tiers::"`.

mod common;

mod corpus_document;
mod exchange_adapter;
mod export_cap;
mod fnv_vector;
mod import_stamp_parity;
mod linked_sqlite_engine_tests;
mod mem_palace_adapter;
mod palace_four_noun;
mod palace_pump_units;
mod privacy_tiers;
mod reconcile_selection;
mod seam_classification;
mod structured_import;
mod vault_containment;
mod wing_vault_layout;
