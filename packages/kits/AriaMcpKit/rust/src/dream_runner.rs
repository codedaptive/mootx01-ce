//! dream_runner.rs — one-shot REM dispatch for `mootx01 dream`.
//!
//! Provides `run_one_dreaming_cycle_with_after_open`: opens a SQLite estate,
//! runs the caller's after-open step, mounts the dreaming queue, iterates the
//! shared REM dispatch table to run every due cycle (ALPHA, THETA, BETA,
//! OMEGA), then pays the model batches (fact extraction, lattice score) and
//! the duty pass (subject backfill, chest re-bin, anomaly sweep, wing-lexicon,
//! room-topics, span encode). The `dream` subcommand reaches it through mootx01's
//! `run_dreaming_cycle` wrapper, passing its own after-open step.
//!
//! Layering: `mootx01` → `aria-mcp::dream_runner` → `neuron-kit` / `genius-locus-kit`.
//! The dream command does not import neuron-kit or genius-locus-kit directly —
//! they route through this module so `mootx01`'s Cargo.toml stays thin
//! (single `aria-mcp` dep, same as the drain command).
//!
//! # REM dispatch table
//!
//! All four cadences (ALPHA, THETA, BETA, OMEGA) are dispatched from the shared
//! `rem_cycle_table()`. ALPHA runs when the queue is non-empty. THETA runs when the
//! 24 h cadence is due. BETA and OMEGA are cadence-gated.
//! The dream_runner and the resident governor both iterate the same table definition —
//! neither re-defines the cycle roster.

mod alpha_window_since;
mod beta_complete_line;
mod beta_policy_gate;
mod configure_hnsw_from_registry;
mod configure_onnx_runtime_then_open;
mod dream_duty_refusal;
mod dream_duty_step;
#[cfg(feature = "test-seams")]
mod dream_hlc;
#[cfg(feature = "test-seams")]
mod dream_reader_fault;
mod dream_run_error;
mod dream_run_result;
mod dream_run_result_impl;
mod epoch_secs_to_iso8601;
mod lattice_activation_failure;
mod lattice_duty_failure;
mod open_alpha_reader;
mod open_dream_reader;
mod pay_dream_duties;
mod pay_model_batches;
#[cfg(feature = "test-seams")]
mod record_alpha_window;
#[cfg(feature = "test-seams")]
mod record_dream_step;
mod run_beta_cycle_entry;
mod run_omega_cycle_entry;
mod run_one_dreaming_cycle_with_after_open;
mod run_rem_cycles;
mod run_theta_cycle_entry;
mod run_with_dreaming_state;
#[cfg(feature = "test-seams")]
mod set_dream_hlc_for_testing;
#[cfg(feature = "test-seams")]
mod set_dream_reader_fault_for_testing;
#[cfg(feature = "test-seams")]
mod take_alpha_window_for_testing;
#[cfg(feature = "test-seams")]
mod take_dream_hlc_for_testing;
#[cfg(feature = "test-seams")]
mod take_dream_reader_fault_for_testing;
#[cfg(feature = "test-seams")]
mod take_dream_steps_for_testing;
mod vector_store_hnsw_adapter;
mod vector_store_hnsw_adapter_graph_maintenance;
mod wall_now_epoch_secs;

pub use configure_hnsw_from_registry::configure_hnsw_from_registry;
use configure_onnx_runtime_then_open::configure_onnx_runtime_then_open;
pub use dream_duty_refusal::DreamDutyRefusal;
pub use dream_run_error::DreamRunError;
pub use dream_run_result::DreamRunResult;
pub use epoch_secs_to_iso8601::epoch_secs_to_iso8601;
#[cfg(feature = "test-seams")]
pub use pay_dream_duties::pay_dream_duties;
#[cfg(feature = "test-seams")]
pub use pay_model_batches::pay_model_batches;
#[cfg(feature = "test-seams")]
use record_alpha_window::record_alpha_window;
#[cfg(feature = "test-seams")]
use record_dream_step::record_dream_step;
pub use run_one_dreaming_cycle_with_after_open::run_one_dreaming_cycle_with_after_open;
#[cfg(feature = "test-seams")]
pub use set_dream_hlc_for_testing::set_dream_hlc_for_testing;
#[cfg(feature = "test-seams")]
pub use set_dream_reader_fault_for_testing::set_dream_reader_fault_for_testing;
#[cfg(feature = "test-seams")]
pub use take_alpha_window_for_testing::take_alpha_window_for_testing;
#[cfg(feature = "test-seams")]
use take_dream_hlc_for_testing::take_dream_hlc_for_testing;
#[cfg(feature = "test-seams")]
use take_dream_reader_fault_for_testing::take_dream_reader_fault_for_testing;
#[cfg(feature = "test-seams")]
pub use take_dream_steps_for_testing::take_dream_steps_for_testing;
pub use vector_store_hnsw_adapter::VectorStoreHNSWAdapter;
// `pay_model_batches` reads the wall clock as `super::wall_now_epoch_secs`, and
// the `mootx01` commands as `aria_mcp::dream_runner::wall_now_epoch_secs`.
pub use wall_now_epoch_secs::wall_now_epoch_secs;

#[cfg(test)]
mod alpha_window_since_tests;
#[cfg(test)]
mod configure_onnx_runtime_then_open_tests;
#[cfg(test)]
mod dream_run_result_impl_tests;
#[cfg(test)]
mod epoch_secs_to_iso8601_tests;
#[cfg(all(test, feature = "native-classifier", unix))]
mod run_one_dreaming_cycle_with_after_open_tests;
