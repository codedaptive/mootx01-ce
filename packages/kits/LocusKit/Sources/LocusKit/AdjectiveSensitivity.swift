import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// @guardian-pair: sensitivity-basis AdjectiveSensitivity.allCases <-> AuditGate.basis[sensitivity].legalValues (raw set equality)
// @guardian-pair: i22-sensitivity-raw sensitivity == 48 <-> AdjectiveSensitivity.secret (rawValue ==)
/// Sensitivity axis on the adjective bitmap — per-row access posture.
/// Lives in bits 6–11 of `Drawer.adjectiveBitmap` (6 bits, 64 values).
/// Per cookbook §2.3 / §2.8.
///
/// Distinct from `Sensitivity` on the provenance bitmap — that is
/// sensitivity *at capture*, a 6-bit scale-gapped encoding at bits
/// 30–35 of the provenance column that deliberately mirrors these
/// raw values (see `Sensitivity.swift`).
/// The adjective sensitivity is a scale-gapped encoding: cases sit at
/// 0/16/32/48 (cookbook §2.3 scale-gapped) to leave room for
/// intermediate tiers without disturbing equality or ordering masks.
/// The qualified type name (`AdjectiveSensitivity` rather than
/// `Sensitivity`) keeps both surfaces visible on `Drawer` without a
/// type-name collision.
public enum AdjectiveSensitivity: Int, Sendable, Codable {
    case normal = 0
    case elevated = 16
    case restricted = 32
    case secret = 48
}
