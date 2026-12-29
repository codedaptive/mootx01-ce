import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - EnrichmentStatus (cookbook §2.5 bits 36-41)

/// Enrichment status — QID resolution lifecycle. Lives in bits 36–41
/// of `provenance` (6 bits per cookbook §2.5).
public enum EnrichmentStatus: Int, Sendable, Codable {
    case none = 0
    case qidPending = 1
    case qidCompleted = 2
    case closureCached = 3
    /// Q-ID could not be resolved by deterministic re-inference and an
    /// enrichment proposal has been filed for human/agent review. A
    /// terminal "in workflow" state, NOT passive pending: the maintenance
    /// daemon's `qidPending` scan does not re-pick these rows, so they
    /// leave the retry backlog. Proposal acceptance moves the row to
    /// `qidCompleted` (cookbook §2.5; Q-ID-completion terminal workflow).
    case qidProposed = 4
    // raws 5–63 reserved
}
