import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// Log severity of this diary entry. Scale-gapped encoding (0/2/4/6)
/// so future intermediate tiers can slot in without disturbing masks.
/// `Comparable` so retrieval filters like `severity >= .warning`
/// compose without raw-value arithmetic. Per spec § 5.6, bits 4–6.
/// Sentinels: raw values 1, 3, 5, 7 return nil on init.
public enum DiarySeverity: Int, Sendable, Codable, Comparable {
    case trace   = 0
    case info    = 2
    case warning = 4
    case error   = 6

    public static func < (lhs: DiarySeverity, rhs: DiarySeverity) -> Bool {
        lhs.rawValue < rhs.rawValue
    }
}
