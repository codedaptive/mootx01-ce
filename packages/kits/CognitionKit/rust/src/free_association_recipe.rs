//! Free association: the "what does this remind you of" recipe (Lens 1,
//! Structure). From one seed memory, wander the wing's drawer-to-drawer tunnel
//! graph with restart (NeuronKit `spreading_activation` over SubstrateML's
//! random walk) and rank the memories the walk keeps landing on. Keystones
//! (global spine) and Constellation (clusters) read the same graph globally.
//! This recipe is seed-relative: it measures personalized relevance, not a
//! global property.
//!
//! Sequencing: the tunnel graph via the coordinator's `recall_tunnels`, then
//! NeuronKit `spreading_activation`. Read-only.
//!
//! Determinism: the walk's PRNG seed is the FNV hash of the seed drawer id,
//! never a clock. The same seed memory always produces the same associations.
//! The Mind Overlap recipe relies on the same property for its shared DP seed.

mod association;
mod run_free_association;

pub use association::Association;
pub use run_free_association::run_free_association;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
