//! The portable orchestration of MigrationBenchmark: the call sequence over a
//! `RecipeSubstrate`.
//!
//! The recipe body sits behind the `RecipeSubstrate` trait, so the call order
//! (derive, capture each entry, benchmark, per plan) and the threading of minted
//! ids and benchmark results into the ranked report can be tested without a live
//! estate. The live path runs the same sequence against mutable estate operations.
//!
//! Every decision (C-13 gate, combined score, ranking, tie-break, duplicate-plan
//! guard, lost-concept union) is delegated to `crate::migration_ranking`. This
//! module adds the call sequence and the disqualify marks. A disqualified plan's
//! branch is marked through `RecipeSubstrate::disqualify_branch` after ranking; it
//! is never discarded here (B-3, I-4). The `tests` submodule (`migration_orchestration/tests.rs`) exercises that
//! sequence with fixtures SEAM-1..3 and the guards.
//!
//! Live-estate execution: `crate::migration_live::LiveRecipeSubstrate` wraps an
//! `EstateCoordinator` and implements `RecipeSubstrate` over GLK and LocusKit.
//! The durable entry point, `crate::migration_live::run_migration_benchmark_sqlite`,
//! runs this sequence over a WAL-mode `SqliteDrawerStore`. Tests in `migration_live`
//! run the full path over `InMemoryDrawerStore` (CK-LIVE-1..9) and over
//! `SqliteDrawerStore` (CK-SQLITE-1..3), including the reopen round-trip.

mod benchmark_outcome;
mod core_report;
mod corpus_entry;
mod disqualification_reason;
mod disqualified_core_impl;
mod migration_benchmark_telemetry;
mod origin_entry;
mod plan_input;
mod plan_result_core;
mod recipe_substrate;
mod run_migration_benchmark;

pub use benchmark_outcome::BenchmarkOutcome;
pub use core_report::CoreReport;
pub use corpus_entry::CorpusEntry;
pub use disqualification_reason::disqualification_reason;
pub use origin_entry::OriginEntry;
pub use plan_input::PlanInput;
pub use plan_result_core::PlanResultCore;
pub use recipe_substrate::RecipeSubstrate;
pub use run_migration_benchmark::run_migration_benchmark;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
