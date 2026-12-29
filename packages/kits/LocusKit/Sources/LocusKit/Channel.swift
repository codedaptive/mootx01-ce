import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - Channel (cookbook §2.5 bits 6-11)

/// Channel axis — the system surface the content arrived on.
/// Lives in bits 6–11 of `provenance` (6 bits per cookbook §2.5).
///
/// Channel is the system surface the content arrived on: UI input methods, MCP
/// agent, dream daemons, federation. Raws 9–14 are reserved per cookbook.
public enum Channel: Int, Sendable, Codable {
    case uiTyped = 0
    case uiVoiced = 1
    case mcpAgent = 2
    case fileImport = 3
    case apiGrounding = 4
    case federationInbound = 5
    case dreamProposal = 6
    case dreamAssociation = 7
    case dreamMiningResult = 8
    // raws 9–14 reserved per cookbook §2.5
    case deviceSensor = 15
    case actuatorOutcome = 16
    // raws 17–63 reserved
}
