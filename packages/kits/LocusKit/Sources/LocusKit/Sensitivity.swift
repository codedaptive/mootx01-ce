import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - Sensitivity (cookbook §2.5 bits 30-35)

/// Sensitivity at capture — per-drawer access posture frozen at the
/// moment of capture. Lives in bits 30–35 of `provenance` (6 bits
/// scale-gapped per cookbook §2.5; mirrors adjective sensitivity raws).
///
/// Scale-gapped (0/16/32/48) to mirror `AdjectiveSensitivity`, so a comparison with
/// the adjective sensitivity is a direct raw-value equality.
public enum Sensitivity: Int, Sendable, Codable {
    case normal = 0
    case elevated = 16
    case restricted = 32
    case secret = 48
}
