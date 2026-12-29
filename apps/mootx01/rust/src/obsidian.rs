//! obsidian — deterministic Obsidian sync-status state machine.
//!
//! Implements the ObsidianStatus discriminated union and its canonical JSON
//! serialization so that vector-in produces byte-identical output to the shared
//! vectors at apps/mootx01/testdata/obsidian-vectors/*.json.
//!
//! # Status Union
//!
//! Discriminator field: "state"
//! Values: starting | scanning | synchronizing | idle | waiting | paused |
//!         interrupted | blocked | failed
//!
//! # Invariants (machine-checkable, mirrored from vector README)
//!
//! 1. checkpointAt and recordCount are BOTH present or BOTH absent (never one
//!    without the other).
//! 2. pendingCount and totalCount are BOTH present or BOTH absent.
//! 3. When both pendingCount and totalCount are present: pendingCount <= totalCount.
//! 4. States interrupted/blocked/failed MUST carry a reason string.
//! 5. States interrupted/failed MUST carry a retryable boolean.
//!
//! # Transition Rules
//!
//! disable: any running state → paused; checkpoint fields PRESERVED.
//! retry:   only permitted when state == interrupted AND retryable == true;
//!          refused (cannot_retry) otherwise.
//!
//! # Canonical JSON
//!
//! Keys are sorted alphabetically (BTreeMap-backed, same pattern as review/build_obj.rs).
//! Values: state/reason/checkpointAt/until as strings; retryable as bool;
//! recordCount/pendingCount/totalCount as integers.
//! The _comment field from vector files is NEVER included in serialized output.

mod can_retry;
mod classify_retryable;
mod normalize_vector_entry;
mod obsidian_status;
mod parse_status;
mod retry_decision;
mod to_canonical_json;
mod transition_disable;
#[cfg(test)]
mod obsidian_test_support;

pub use can_retry::can_retry;
pub use classify_retryable::classify_retryable;
pub use normalize_vector_entry::normalize_vector_entry;
pub use obsidian_status::ObsidianStatus;
pub use parse_status::parse_status;
pub use retry_decision::RetryDecision;
pub use to_canonical_json::to_canonical_json;
pub use transition_disable::transition_disable;
