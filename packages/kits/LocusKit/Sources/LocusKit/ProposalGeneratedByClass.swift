import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - ProposalGeneratedByClass

/// What class of producer generated this proposal. Per cookbook §2.4
/// bits 18–23. Contiguous encoding; 5 used (raws 0…4).
///
/// `.dreamingDaemon` is the background dreaming pass, `.mcpAgent` an
/// MCP-connected agent, `.federationSync` a federation inbound,
/// `.manual` a hand-authored proposal, and `.tierAggregator` a
/// tier-rollup producer.
public enum ProposalGeneratedByClass: Int, Sendable, Codable {
    case dreamingDaemon = 0
    case mcpAgent = 1
    case federationSync = 2
    case manual = 3
    case tierAggregator = 4
}
