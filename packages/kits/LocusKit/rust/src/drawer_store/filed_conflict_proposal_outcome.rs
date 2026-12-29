/// One non-stale result in a successful batch, in request order.
/// Stale is batch-level so a filed result cannot contain a partial stale outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FiledConflictProposalOutcome {
    Created { tunnel_id: String, lifecycle: String },
    Existing { tunnel_id: String, lifecycle: String },
    Settled,
}
