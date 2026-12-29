import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - Drawer state-cluster predicates

public extension Drawer {

    /// True when the row sits in Cluster A (active / becoming) per
    /// cookbook §2.3 — `.active`, `.pending`, `.contested`, or
    /// `.accepted`. Cookbook semantics: accepted is audit-grade
    /// becoming-true belief, still movable along its cookbook §9.3 edges.
    ///
    /// Mathematically equivalent to `(state.rawValue >> 4) & 0x3 == 0`.
    var isCurrentlyBelieved: Bool {
        switch state {
        case .active, .pending, .contested, .accepted: return true
        default: return false
        }
    }

    /// True when the row sits in Cluster B (superseded / historical)
    /// per cookbook §2.3 — `.superseded`, `.decayed`, `.withdrawn`, or
    /// `.expired`.
    ///
    /// Mathematically equivalent to `(state.rawValue >> 4) & 0x3 == 1`.
    var isKnewPast: Bool {
        switch state {
        case .superseded, .decayed, .withdrawn, .expired: return true
        default: return false
        }
    }

    /// True when the row sits in Cluster C (terminal) per cookbook
    /// §2.3 — `.rejected` or `.tombstoned`.
    /// Cookbook semantics: cluster C is "externally rejected / removed,"
    /// not "no further transitions" (which `accepted` satisfies but
    /// rejected/tombstoned also satisfy).
    ///
    /// Mathematically equivalent to `(state.rawValue >> 4) & 0x3 == 2`.
    var isTerminal: Bool {
        switch state {
        case .rejected, .tombstoned: return true
        default: return false
        }
    }
}
