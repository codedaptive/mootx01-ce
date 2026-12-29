// DutyClaimLease.swift — the claim-holder lease on each duty stream.
//
// Every duty claim is made under a heartbeated stream lease named
// `duty-claim-<kind>`, taken through the queue checkpoint store's
// `acquireDrainLease` (a unique token per acquire, a 5 s heartbeat, a no-op
// lease on an in-memory queue). A live drainer keeps its lease fresh for the
// whole claim, batch and replies, so a claim whose stream lease is absent or
// stale belongs to a process that died, and the mount reclaims it
// (`reclaimDutyClaims`).

import QueueKit

/// The outcome of asking for a duty stream's claim lease.
enum DutyClaimLease: Sendable {
    /// This process holds the lease until `release()` (or deinit).
    case held(QueueCheckpointLease)
    /// Another live holder has the lease: its claims are in progress.
    case heldByOther
    /// The backend has no drain lease (PostgreSQL, or no durable queue for a
    /// persistent estate): claims are made without one. Carries the reason.
    case unavailable(String)
}
