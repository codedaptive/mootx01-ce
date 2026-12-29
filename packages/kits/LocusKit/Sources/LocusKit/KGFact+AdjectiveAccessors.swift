import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - Adjective accessor (mirrors Drawer pattern)

public extension KGFact {

    /// Decode bits 18–23 of `adjectiveBitmap` as a `Trust` (6-bit field,
    /// cookbook §2.3 / §5.5 — shared with Drawer). Returns `.ambient` for
    /// unrecognised raw values, matching `Drawer.trust` in `Drawer+AdjectiveAccessors.swift`.
    /// The four-axis adjective bitmap is shared with `Drawer`; `KGFact`
    /// exposes all four axes (`state`, `adjectiveSensitivity`,
    /// `exportability`, `trust`) so a fact can be filtered by the same
    /// retrieval-layer predicates as its source drawer. Encoding and
    /// fail-closed defaults match the `Drawer` accessors in `Drawer+AdjectiveAccessors.swift`.
    /// A trust floor must also check the raw is declared (see `Trust`).
    var trust: Trust {
        // Cookbook §2.3: trust at bits 18–23.
        Trust(rawValue: Int(BitField.extractField(adjectiveBitmap, shift: 18, width: 6))) ?? .ambient
    }

    /// Decode bits 0–5 of `adjectiveBitmap` as a `State`. Returns `.rejected`
    /// for unrecognised raw values: cluster C, outside the currently-believed
    /// set, so the typed accessor never reads an unknown fact as a live belief.
    /// The recall filters in `BitmapEvaluator` admit only the declared raws of
    /// each cluster, so an undeclared raw matches no cluster filter, the same
    /// unknown-row reading this accessor gives (LOCUSKIT_SPEC § B-8c). Cookbook
    /// §2.3 6-bit field. Mirrors `Drawer.state`.
    var state: State {
        // Cookbook §2.3: state at bits 0–5.
        State(rawValue: Int(BitField.extractField(adjectiveBitmap, shift: 0, width: 6))) ?? .rejected
    }

    /// Decode bits 6–11 of `adjectiveBitmap` as an `AdjectiveSensitivity`.
    /// Returns `.secret` for unrecognised raw values, the most sensitive
    /// tier, so an undeclared fact is never read as less sensitive than it
    /// may be. Named `adjectiveSensitivity` (not `sensitivity`) to match the
    /// `Drawer` convention and stay unambiguous about which bitmap axis is
    /// read. Cookbook §2.3 6-bit field. Mirrors `Drawer.adjectiveSensitivity`.
    var adjectiveSensitivity: AdjectiveSensitivity {
        // Cookbook §2.3: sensitivity at bits 6–11.
        AdjectiveSensitivity(rawValue: Int(BitField.extractField(adjectiveBitmap, shift: 6, width: 6))) ?? .secret
    }

    /// Decode bits 12–17 of `adjectiveBitmap` as an `AdjectiveExportability`.
    /// Returns `.private_` for unrecognised raw values — non-exportable is
    /// the safe fallback for an unknown encoding. Cookbook §2.3 6-bit field.
    /// Mirrors `Drawer.exportability`.
    var exportability: AdjectiveExportability {
        // Cookbook §2.3: exportability at bits 12–17.
        AdjectiveExportability(rawValue: Int(BitField.extractField(adjectiveBitmap, shift: 12, width: 6))) ?? .private_
    }
}
