/// A host's duty state, as the admin listing reports it (`GET /api/admin/estates`,
/// `dutyState`). The words are the shared fixture's `dutyStates`
/// (`Tests/Conformance/aria_admin_estates_shape.json`), so both ports write the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstateDutyState {
    /// Constructed and not yet started.
    NotStarted,
    /// A start is in flight: from the top of `start` until `launch` returns Ok.
    Starting,
    /// Started and serving.
    Running,
    /// Stopped, or a failed start, which runs the same stop as a shutdown.
    Stopped,
    /// No host serves the estate. No `EstateHost` reports it: the listing writes it
    /// for an estate only the dispatcher registered, and for every estate in a
    /// serve that runs no host roster.
    Unhosted,
}
