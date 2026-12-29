//! Constellation, the "emergent themes" recipe (Lens 1, Structure).
//! Reads a wing's drawer-to-drawer tunnel graph and clusters it into the
//! communities the user never explicitly named (Louvain via NeuronKit
//! `constellations`). The companion to Keystones over the same graph: keystones
//! finds the spine, constellation finds the constellations.
//!
//! Sequencing only: the tunnel graph via GLK `recall_tunnels`, then NeuronKit
//! `constellations` (SubstrateML community detection). Read-only.

mod run_constellation;

pub use run_constellation::run_constellation;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
