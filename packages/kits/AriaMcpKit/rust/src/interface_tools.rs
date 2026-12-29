//! Helpers behind the ARIA tools, one public item per file in
//! `interface_tools/` with any private helper only that file uses; the
//! `*_tests.rs` files hold their tests together, and `ever_accepted_messages.rs`
//! and `reindex_windows.rs` are two constant families whose headers say why
//! they share a file. The module holds:
//! the reindex runners (`start_reindex`, `run_reindex_responsive`, the
//! drawer pass and the fact-vector pass) and their error
//! (`ReindexSweepError`), the seed JSON import
//! (`import_json_seed`), the text of verb and
//! gate-rejection errors, the once-accepted refusal messages, the FDC
//! reclassification helpers (`FdcReclassifyMode`, `normalized_fdc_code`,
//! `should_repair_fdc_anchor`, `classify_contents_in_parallel`) and
//! `note_usage`. The tools themselves are declared in `v2/catalog.rs`.
//!
//! `DEFAULT_LATTICE_CODE` is the `"000"` unclassified sentinel the FDC
//! reclassification helpers treat as "no anchor yet".

mod classify_contents_in_parallel;
mod default_lattice_code;
mod describe_gate_rejection;
mod describe_verb_dispatch_error;
mod describe_verb_error;
mod drive_fact_vector_pass;
mod ever_accepted_messages;
mod fact_pass_page;
mod fdc_recalced_data_version_meta_key;
mod fdc_reclassify_mode;
mod fdc_reclassify_mode_impl;
mod import_json_seed;
mod json_import_failure;
mod json_import_receipt;
mod normalized_fdc_code;
mod normalized_qid;
mod note_usage;
mod queue_unqueued_encode_owed;
mod reindex_launch;
mod reindex_sweep_error;
mod reindex_windows;
mod run_fact_vector_pass;
mod run_reindex_missing_drawers;
mod run_reindex_responsive;
mod run_reindex_responsive_signalling;
mod should_repair_fdc_anchor;
mod spawn_fact_vector_pass;
mod start_reindex;
mod start_reindex_signalling;
mod wait_for_encode_idle;
mod wait_for_idle_depth;

#[cfg(test)]
#[path = "interface_tools_fact_pass_tests.rs"]
mod fact_pass_tests;
#[cfg(test)]
mod gate_rejection_tests;
#[cfg(test)]
mod encode_wait_tests;
#[cfg(test)]
mod run_reindex_missing_drawers_tests;

pub use ever_accepted_messages::{EVER_ACCEPTED_ERASE_MESSAGE, EVER_ACCEPTED_OWNER_PATH};
pub use import_json_seed::import_json_seed;
pub use json_import_failure::JsonImportFailure;
pub use json_import_receipt::JsonImportReceipt;
pub use queue_unqueued_encode_owed::queue_unqueued_encode_owed;
pub use reindex_launch::ReindexLaunch;
pub use reindex_sweep_error::ReindexSweepError;
pub use start_reindex::start_reindex;
pub use start_reindex_signalling::start_reindex_signalling;

pub(crate) use classify_contents_in_parallel::classify_contents_in_parallel;
pub(crate) use default_lattice_code::DEFAULT_LATTICE_CODE;
pub(crate) use describe_gate_rejection::describe_gate_rejection;
pub(crate) use describe_verb_dispatch_error::describe_verb_dispatch_error;
pub(crate) use fdc_recalced_data_version_meta_key::FDC_RECALCED_DATA_VERSION_META_KEY;
pub(crate) use fdc_reclassify_mode::FdcReclassifyMode;
pub(crate) use normalized_fdc_code::normalized_fdc_code;
pub(crate) use normalized_qid::normalized_qid;
pub(crate) use note_usage::note_usage;
pub(crate) use should_repair_fdc_anchor::should_repair_fdc_anchor;
pub(crate) use spawn_fact_vector_pass::spawn_fact_vector_pass;
