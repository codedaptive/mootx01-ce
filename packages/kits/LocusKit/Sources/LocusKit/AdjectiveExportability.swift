import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// @guardian-pair: exportability-basis AdjectiveExportability.allCases <-> AuditGate.basis[exportability].legalValues (raw set equality)
// @guardian-pair: i22-exportability-raw exportability == 32 <-> AdjectiveExportability.public_ (rawValue ==)
/// Exportability axis — whether a row may leave the local estate.
/// Lives in bits 12–17 of `Drawer.adjectiveBitmap` (6 bits, 64
/// values; 2 used, 62 reserved). Per cookbook §2.3.
///
/// Two cases at scale-gapped raw values 0 and 32 leave generous room
/// for intermediate tiers (e.g., a future `restrictedShare` between
/// private and public) to slot in without disturbing existing
/// equality masks. Case names use trailing underscores because
/// `private` and `public` are reserved Swift keywords.
public enum AdjectiveExportability: Int, Sendable, Codable {
    case private_ = 0
    case public_ = 32
}
