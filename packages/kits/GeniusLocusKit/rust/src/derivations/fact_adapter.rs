//! The fact extraction duty's adapter onto shared derivation identities
//! (`FactDerivationAdapter`): work keys, attempt records, guarded untyped and
//! typed publication, the typed progress checkpoint, and the coordinator's
//! accepted-fact reads.

mod accepted_fact_derivation;
mod fact_artifact_bytes;
mod fact_derivation_adapter;
mod fact_rejection_code;
mod guard_trace;
mod publication_guard;
mod publish;
mod publish_typed;
mod record_attempt;
mod state_field_mask;
mod typed_canonical;
mod typed_fact_append;
mod typed_fact_candidate;
mod typed_fact_progress;
#[cfg(test)]
mod mixed_fact_metadata_tests;

pub use fact_derivation_adapter::FactDerivationAdapter;
pub(crate) use state_field_mask::STATE_FIELD_MASK;
pub(crate) use typed_fact_candidate::TypedFactCandidate;
pub(crate) use typed_fact_progress::TypedFactProgress;


/// The fact-result wire form: `filedAt` in reference-date seconds, pinned by
/// a shared fixture.
#[cfg(test)]
mod fact_artifact_filed_at_tests;

// The publish-guard sweeps drive the crate-private `publish_typed_with_profile` route and the untyped
// `publish` route directly, so they are wired here as a sibling file rather than placed in
// the integration tests.
#[cfg(test)]
#[path = "fact_adapter_publish_state_sweep_tests.rs"]
mod publish_state_sweep_tests;

#[cfg(test)]
#[path = "fact_adapter_sqlite_tests.rs"]
mod sqlite_contract_tests;
