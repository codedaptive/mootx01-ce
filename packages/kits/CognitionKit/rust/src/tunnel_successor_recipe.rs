//! TunnelSuccessor: directed-tunnel successor prediction. Given an anchor memory,
//! follow its outgoing tunnels (the directed association graph) and rank the
//! targets by frequency.
//!
//! This is not Anticipate (Lens 8). Anticipate learns action-outcome and temporal
//! causality from SubstrateML's `action_outcome` matrix, fed by the HLC audit-event
//! stream (see `anticipate_recipe`). This recipe reads only the explicit graph:
//! what the author linked downstream. The name matches what it computes.
//!
//! Sequencing over GLK `recall_tunnels`. Read-only.

mod run_tunnel_successor;
mod successor;

pub use run_tunnel_successor::run_tunnel_successor;
pub use successor::Successor;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
