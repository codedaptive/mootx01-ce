// brain/duty_claim_lease/duty_claim_lease.rs — what taking a duty's claim
// lease found.

/// What taking a duty's claim lease found.
pub(crate) enum DutyClaimLease {
    /// This process holds the lease (a no-op lease on an in-memory queue).
    Held(queuekit::QueueCheckpointLease),
    /// Another live process holds the lease: its claims are live.
    HeldElsewhere,
    /// No lease can be taken (no durable checkpoint store for the queue, or a
    /// backend without one): the claim goes ahead without a lease.
    Unavailable,
}
