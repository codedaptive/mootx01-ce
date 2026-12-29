//! R-284: the GeniusLocusKit dream sink writes a gated REM-ALPHA co-recall
//! pair as a dreamed tunnel, revives the pair's retired dreamed tunnel under
//! the same id, never touches a declared tunnel, writes nothing for an
//! ungated candidate, and counts creates and revivals against one bound.
//! The entry point is `EstateCoordinator::write_dreamed_tunnels`, the GLK
//! method NeuronKit's `EstateDreamingSink` calls for the dreaming daemon.
//! Twin of Swift `Tests/GeniusLocusKitTests/DreamedTunnel*Tests.swift`:
//! `DreamedTunnelCreateTests`, `DreamedTunnelReviveTests`,
//! `DreamedTunnelReviveTieTests`, `DreamedTunnelBoundTests`, `DreamedTunnelAuditFailureTests`,
//! `DreamedTunnelUntouchedTests` and `DreamedTunnelRefusalTests`, with their
//! shared setup in `DreamedTunnelSinkSupport.swift`.

mod audit_failure;
mod bound;
mod create;
mod refusal;
mod revive;
mod revive_tie;
mod support;
mod untouched;
