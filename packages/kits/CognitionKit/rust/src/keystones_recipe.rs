//! Keystones: the "spine of your thinking" recipe (Lens 1, Structure).
//! Reads a wing's drawer-to-drawer tunnel graph from the estate and ranks the
//! load-bearing memories by eigenvalue centrality, returning the top K.
//!
//! The recipe only sequences. It reads the graph via the coordinator
//! (`recall_tunnels`) and ranks via NeuronKit `keystones`, which surfaces
//! SubstrateML's `EigenvalueCentrality`. It has no capability gate: it composes
//! a structural graph read, not one of the declared `NeuronKitCapability`
//! reasoning functions. Read-only, with no estate write.

mod run_keystones;

pub use run_keystones::run_keystones;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
