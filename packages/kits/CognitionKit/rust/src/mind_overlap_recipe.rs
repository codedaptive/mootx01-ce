//! MindOverlap: the "where two minds converge vs diverge" recipe (Lens 9,
//! Federated), privacy-preserving. Each estate's drawers are fingerprinted under
//! a shared hyperplane family, so the spaces are comparable, and reduced to one
//! differentially-private aggregate (NeuronKit `dp_summary`). The two aggregates
//! are compared with `summary_overlap`. Each drawer is fingerprinted locally, but
//! only the two summaries are compared, so neither estate's raw content crosses
//! the estate boundary. Read-only.
//!
//! Distinct from `estate_divergence_recipe`, which reads both estates' room
//! distributions directly.
//!
//! The shared family and shared DP seed derive deterministically from both estate
//! UUIDs. The UUIDs stand in for the pairing handshake: a shared nonce, so both
//! sides reduce into comparable, comparably-noised spaces. The federation transport
//! (a pairing handshake across a real boundary) sits above this module. The
//! privacy-preserving computation is here.

mod mind_overlap;
mod run_mind_overlap;
mod shared_key;

pub use mind_overlap::MindOverlap;
pub use run_mind_overlap::run_mind_overlap;
pub(crate) use shared_key::shared_key;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
