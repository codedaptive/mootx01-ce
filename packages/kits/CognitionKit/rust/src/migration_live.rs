//! Live migration-benchmark recipe execution. This is the real `RecipeSubstrate`
//! adapter that binds `migration_orchestration` to the Rust substrate.
//!
//! `migration_orchestration::run_migration_benchmark` is substrate-agnostic. It
//! sequences derive, capture, and benchmark over a `RecipeSubstrate`, and it is
//! conformance-gated with a deterministic fake. This module supplies the live
//! implementation of that seam, so the recipe runs over the chain
//! `GLK COW branch verbs → NeuronKit benchmark → CognitionKit recipe`.
//!
//! Each seam op maps to the real substrate:
//!   - derive_branch → `neuron_kit::branch_ops::derive_branch`, which forwards to
//!     `EstateCoordinator::glk_derive_branch`
//!   - capture       → branch `capture` of a `CaptureFrame` built with channel
//!     `.typed`, the room, `LatticeAnchor::udc(lattice_code)`,
//!     `addedBy = "migration-{plan}"`, the embedding model, and sensitivity
//!   - benchmark     → `neuron_kit::benchmark_branch` over the id-correlated
//!     corpus (one content-matched recall frame per entry; the scoring math is
//!     gated in neuron_kit)
//!   - disqualify_branch → `EstateCoordinator::glk_disqualify_branch`, which sets the
//!     disqualification marker and leaves the branch `Active`. Discard is a separate,
//!     confirmed step (`confirm_migration_discard`).
//!
//! The `RecipeSubstrate` seam is fallible. Each op returns
//! `Result<_, SubstrateError>`, so this adapter maps GLK and branch errors into a
//! `SubstrateError` (operation and detail) rather than panicking.
//! `run_migration_benchmark` propagates it as `RecipeRunError::Substrate`,
//! alongside the recipe's own `RecipeRunError::Recipe` guard failures.
//!
//! ## Production entry point
//!
//! `run_migration_benchmark_sqlite` wires a SQLite-backed `EstateCoordinator`
//! into `run_migration_benchmark`. It takes the same config surface (origin
//! corpus, plans, and `now`, passed in for determinism) and runs the same call
//! sequence per plan: derive, capture, benchmark. It opens the estate over
//! `SqliteDrawerStore::from_path`, opens the coordinator with that store, and
//! drives `LiveRecipeSubstrate`. The tests under `migration_live/tests/`
//! run the same path over `InMemoryDrawerStore`. The production path uses a
//! durable WAL-mode SQLite backend.

mod branch_status_name;
mod confirm_migration_discard;
mod confirm_migration_promotion;
mod confirm_migration_promotion_by_id;
mod discard_pass;
mod live_recipe_substrate;
mod live_recipe_substrate_recipe_substrate;
mod migration_discard_outcome;
mod migration_discard_status;
mod parse_branch_id;
mod refuse_terminal_losers;
mod run_migration_benchmark_sqlite;
mod sorted_distinct_ids;

pub use confirm_migration_discard::confirm_migration_discard;
pub use confirm_migration_promotion::confirm_migration_promotion;
pub use confirm_migration_promotion_by_id::confirm_migration_promotion_by_id;
pub use live_recipe_substrate::LiveRecipeSubstrate;
pub use migration_discard_outcome::MigrationDiscardOutcome;
pub use migration_discard_status::MigrationDiscardStatus;
pub use run_migration_benchmark_sqlite::run_migration_benchmark_sqlite;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
