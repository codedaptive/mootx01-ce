import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// What kind of actor produced this diary entry. Contiguous encoding,
/// 5 cases used, raw values 5–7 reserved. Per spec § 5.6, bits 7–9.
public enum DiaryActorClass: Int, Sendable, Codable {
    case user            = 0
    case substrateDaemon = 1
    case mcpAgent        = 2
    case migrationTool   = 3
    case federationPeer  = 4
    // 5–7 reserved
}
