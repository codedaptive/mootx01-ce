/// A serializable contradiction filing has a distinct creation, replay,
/// settlement and stale result. A settled decision deliberately carries no
/// tunnel id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AtomicConflictProposalOutcome {
    Created { tunnel_id: String, lifecycle: String },
    Existing { tunnel_id: String, lifecycle: String },
    Settled,
    /// The selected evidence does not match the fresh rows: a drawer is
    /// missing or tombstoned, the pair key or a digest differs, a lifecycle
    /// state left cluster A, a sensitivity field is unrecognised, or an
    /// endpoint room is not active. Nothing is written; the caller answers
    /// `proposal_stale` and the hunt must run again.
    Stale,
}
