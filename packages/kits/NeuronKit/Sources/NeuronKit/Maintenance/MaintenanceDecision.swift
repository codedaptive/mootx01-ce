// MaintenanceDecision.swift
//
// The DETERMINISTIC DECISION CORE of the maintenance daemon's cycle
// (NEURONKIT_SPEC § 4 I-3, § 5 B-4a; steps 0–4), factored out of
// `MaintenanceDaemon` so it is a pure function of pre-gathered, identity-
// free inputs — no actor, no seam I/O, no clock, no substrate value type.
// This is conformance-gated against shared fixtures.
//
// What stays in the actor: the async seam reads, the I-3 secret-AND-public
// predicate on `Drawer` (a substrate type), the GLK-owned
// `AuditChainVerifier.verify` call,
// the proposal emission, the `ProposeFrame` + justification construction
// (the kind/justification text is not part of the portable contract), and
// the across-cycle state. `decide` lives in MaintenanceDecision+Decide.swift.
//
// What lives in `MaintenanceDecision` is every DECISION that needs no substrate type:
// the five scan-category KEY FORMATS, the SCAN ORDERING into one emission
// list, the threshold predicates (decay/tombstone strict `>`; byReference
// `>=`), the crosser COUNTS, and the B-4 idempotency dedup
// (a key proposed in a prior cycle — or earlier this cycle — is suppressed,
// not re-emitted). Splitting decision from I/O keeps the decisions
// conformance-gateable.

import Foundation

/// Pure maintenance-cycle decision logic used by `MaintenanceDaemon`. No
/// substrate types appear in the signatures; ids and scope keys are plain `String`.
public enum MaintenanceDecision {

    /// The stable broken-entry tag used in the audit-integrity key and
    /// target: the first-broken epoch-milliseconds string, or `"unknown"`.
    public static func brokenTag(_ firstBrokenAtMillis: Int64?) -> String {
        firstBrokenAtMillis.map(String.init) ?? "unknown"
    }
}
