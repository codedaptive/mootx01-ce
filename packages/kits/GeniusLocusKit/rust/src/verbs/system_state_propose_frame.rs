//! `SystemStateProposeFrame`: the input to
//! `EstateCoordinator::propose_system_state`. Twin of Swift
//! `GeniusLocusKit.SystemStateProposeFrame`.

/// A proposal about a system-state key rather than a drawer.
///
/// `target` names the key (for example `"audit-break-<tag>"`); it is never
/// looked up as a drawer. `id` is supplied by the caller because GLK mints no
/// proposal id, which keeps the filed row deterministic.
#[derive(Debug, Clone, PartialEq)]
pub struct SystemStateProposeFrame {
    /// Caller-supplied proposal id; must be non-empty.
    pub id: String,
    /// The system-state key the proposal is about; must be non-empty.
    pub target: String,
    /// Brain-layer kind, mapped to the substrate kind before filing.
    pub kind: crate::brain::scheduler::api::ProposalKind,
    pub justification: Option<String>,
}
