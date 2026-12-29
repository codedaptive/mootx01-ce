//! Fail-closed admission of drawers read under a live sensitivity grant.
//!
//! A restricted or secret drawer is served only after its
//! `sensitivity_read_under_grant` audit row is written. A drawer whose audit
//! fails is left out exactly as if the ceiling had gated it, and one
//! diagnostic line is produced for it. The caller supplies the audit write
//! and, for ranked reads, a rerun that excludes the failed ids. The module
//! holds no coordinator and writes no audit row itself; `ReadGate` and
//! `admit_ranked_matches` print their diagnostic lines to stderr.

mod admit;
mod admit_ranked_matches;
mod admit_with_rerun;
mod audit_state;
mod audit_state_impl;
mod diagnostic_line;
mod maximum_reruns;
mod read_gate;
mod read_gate_impl;
mod read_under_grant_admission;
mod read_under_grant_candidate;
mod read_under_grant_candidate_from_drawer;

pub use admit::admit;
pub use admit_ranked_matches::admit_ranked_matches;
pub use admit_with_rerun::admit_with_rerun;
pub use maximum_reruns::MAXIMUM_RERUNS;
pub use diagnostic_line::diagnostic_line;
pub use read_gate::ReadGate;
pub use read_under_grant_admission::ReadUnderGrantAdmission;
pub use read_under_grant_candidate::ReadUnderGrantCandidate;
