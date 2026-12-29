import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// Lifecycle state of a tunnel — analogous to `State` on a drawer
/// but with a smaller closed set tailored to relationship rows.
/// Per spec § 5.6. Contiguous encoding.
public enum TunnelLifecycle: Int, Sendable, Codable {
    case active = 0
    case proposed = 1
    case superseded = 2
    case withdrawn = 3
}
