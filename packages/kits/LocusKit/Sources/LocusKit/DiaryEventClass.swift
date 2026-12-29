import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// What kind of substrate event this diary entry records.
/// Contiguous encoding, 12 cases used, raw values 12–15 reserved.
/// Per spec § 5.6, bits 0–3.
public enum DiaryEventClass: Int, Sendable, Codable {
    case capture        = 0   // a drawer or KGFact was written
    case mutation       = 1   // an adjective bitmap field was updated
    case withdraw       = 2   // state moved to the withdrew cluster
    case expunge        = 3   // hard removal from the estate
    case propose        = 4   // a proposal was emitted
    case associate      = 5   // an association tunnel was created
    case learn          = 6   // an agent updated a belief or model
    case signalEmission = 7   // a standing signal fired
    case maintenance    = 8   // substrate maintenance pass completed
    case migration      = 9   // data migrated in or out of estate
    case training       = 10  // training event recorded
    case auditTombstone = 11  // an audit row was tombstoned
    // 12–15 reserved
}
