import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - Adjective accessor (mirrors KGFact / Drawer pattern)

public extension Proposal {

    /// Decode bits 0–5 of `adjectiveBitmap` as a `State` (6-bit field,
    /// cookbook §2.3 — shared with `Drawer`). Returns `.rejected` for an
    /// undeclared raw value, matching `Drawer.state` and `KGFact.state`.
    /// `state` is the axis a proposal moves through over its lifecycle:
    /// `pending` while it awaits confirmation, then `accepted`, `rejected`,
    /// or `withdrawn`. It is the adjective axis surfaced here, the way
    /// `KGFact` surfaces `trust`.
    var state: State {
        // Cookbook §2.3: state at bits 0–5.
        State(rawValue: Int(BitField.extractField(adjectiveBitmap, shift: 0, width: 6))) ?? .rejected
    }

    /// Decode bits 6–11 of `adjectiveBitmap` as an `AdjectiveSensitivity`
    /// (6-bit scale-gapped field, cookbook §2.3). Returns `.secret` for an
    /// undeclared raw value: the most restrictive tier, so a proposal whose
    /// tier is unknown is never read as less sensitive than it may be.
    ///
    /// Stamped by `Estate.propose` from the target drawer's tier
    /// (§D.2 sensitivity inheritance). Mirrors `Drawer.adjectiveSensitivity`
    /// and `Tunnel.adjectiveSensitivity` — the same adjective bitmap layout
    /// is shared across all three nouns.
    var adjectiveSensitivity: AdjectiveSensitivity {
        // Cookbook §2.3: sensitivity at bits 6–11.
        AdjectiveSensitivity(
            rawValue: Int(BitField.extractField(adjectiveBitmap, shift: 6, width: 6))) ?? .secret
    }
}
