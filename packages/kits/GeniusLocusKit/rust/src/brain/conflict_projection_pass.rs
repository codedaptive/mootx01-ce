// conflict_projection_pass.rs — the typed lane's projection pass.
//
// The typed lane's projection step: KGFacts → ConflictSignatures
// plus the in-memory coordinate index that buckets signatures by
// (key, dimension) so evaluation is pairwise-within-bucket, never O(N²)
// over the whole fact table. Contract:
// docs/reference/SUBSTRATEML_SPEC.md § 5.27; the value/identity types live in
// substrate_ml::conflict_projection.
//
// This layer is PURE and deterministic: facts and per-drawer event times
// come in, signatures and diagnostics come out. No estate reads, no
// clock, no I/O — the estate-reading orchestration (drawer hydration,
// evaluator sweep, report lines) lives with the caller.

mod conflict_coordinate_index;
mod conflict_key;
mod conflict_projection_diagnostics;
mod conflict_projection_result;
mod default_bucket_cap;
mod evidence_locator_for_fact;
mod project;

pub use conflict_coordinate_index::ConflictCoordinateIndex;
pub use conflict_key::conflict_key;
pub use conflict_projection_diagnostics::ConflictProjectionDiagnostics;
pub use conflict_projection_result::ConflictProjectionResult;
pub use default_bucket_cap::DEFAULT_BUCKET_CAP;
pub use evidence_locator_for_fact::evidence_locator_for_fact;
pub use project::project;

#[cfg(test)]
mod conflict_projection_pass_tests;
