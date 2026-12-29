import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - Confirmation (cookbook §2.5 bits 18-23)

/// Confirmation axis — review status. Lives in bits 18–23 of
/// `provenance` (6 bits per cookbook §2.5).
///
/// The cases contested, superseded and tombstoned belong in the adjective bitmap's
/// State field, not on this axis.
public enum Confirmation: Int, Sendable, Codable {
    case unconfirmed = 0
    case userConfirmed = 1
    case automatedConfirmed = 2
    case peerConfirmed = 3         // cross-estate confirmation
    case actuatorConfirmed = 4
    // raws 5–63 reserved
}
