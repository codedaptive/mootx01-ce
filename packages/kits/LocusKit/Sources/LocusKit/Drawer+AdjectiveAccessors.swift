import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - Drawer accessors

public extension Drawer {

    /// Decode bits 0–5 of `adjectiveBitmap` as a `State`. Returns
    /// `.rejected` for unrecognised raw values. `.rejected` is cluster C,
    /// outside the currently-believed set (`isCurrentlyBelieved`), so the typed
    /// accessor never reads an unknown row as a live belief. It is not
    /// `.tombstoned`: NeuronKit treats tombstoned as dead, and tombstoned claims
    /// erased content, which an unknown row does not establish. The recall
    /// filters in `BitmapEvaluator` admit only the declared raws of each
    /// cluster, so an undeclared raw matches no cluster filter, the same
    /// unknown-row reading this accessor gives (LOCUSKIT_SPEC § B-8c).
    /// Cookbook §2.3 6-bit field.
    var state: State {
        // Cookbook §2.3: state at bits 0–5.
        State(rawValue: Int(BitField.extractField(adjectiveBitmap, shift: 0, width: 6))) ?? .rejected
    }

    /// Decode bits 6–11 of `adjectiveBitmap` as an
    /// `AdjectiveSensitivity`. Returns `.secret` for unrecognised raw
    /// values: an undeclared tier is read as the most sensitive, so no
    /// downward access gate lets it through. Named `adjectiveSensitivity`
    /// rather than `sensitivity` to avoid colliding with the
    /// provenance-bitmap `sensitivity` accessor declared in
    /// `Drawer+ProvenanceAccessors.swift`.
    /// Cookbook §2.3 6-bit field.
    var adjectiveSensitivity: AdjectiveSensitivity {
        // Cookbook §2.3: sensitivity at bits 6–11.
        AdjectiveSensitivity(rawValue: Int(BitField.extractField(adjectiveBitmap, shift: 6, width: 6))) ?? .secret
    }

    /// Decode bits 6–11 of `adjectiveBitmap` UP to the nearest declared
    /// tier at or above the raw (`AdjectiveSensitivity.upward(raw:)`): an
    /// off-tier raw counts as the more sensitive tier, so 40 reads as
    /// `.secret`, and 1–16 reads as `.elevated`. Read-up gates use this
    /// accessor (or a raw-field threshold). The tombstone, GeniusLocusKit
    /// consolidation, the vague recall hop-1 gate and the community review's
    /// listing read up (LOCUSKIT_SPEC § B-8c). `adjectiveSensitivity`, the
    /// downward decode, maps every undeclared raw to `.secret`, so it is never
    /// less strict than this accessor, and the two agree on every declared tier.
    var adjectiveSensitivityReadUp: AdjectiveSensitivity {
        AdjectiveSensitivity.upward(raw: BitField.extractField(adjectiveBitmap, shift: 6, width: 6))
    }

    /// Decode bits 12–17 of `adjectiveBitmap` as an
    /// `AdjectiveExportability`. Returns `.private_` for unrecognised
    /// raw values — defaulting to non-exportable is the safe fallback
    /// for an unknown encoding. Cookbook §2.3 6-bit field.
    var exportability: AdjectiveExportability {
        // Cookbook §2.3: exportability at bits 12–17.
        AdjectiveExportability(rawValue: Int(BitField.extractField(adjectiveBitmap, shift: 12, width: 6))) ?? .private_
    }

    /// Decode bits 18–23 of `adjectiveBitmap` as a `Trust`. Returns
    /// `.ambient` for unrecognised raw values. `.ambient` is the least-trusted
    /// declared case in meaning, so an undeclared trust is never read as
    /// `.verbatim` (unqualified content as filed) or `.canonical`. `Trust`
    /// compares by raw value, though, so `.ambient` orders above `.canonical`:
    /// a trust floor must also check that the raw is declared (see `Trust`).
    /// The `Trustworthy` filter reads the raw field and refuses every raw at or
    /// above 4, so it refuses an undeclared row either way; `.ambient` makes the
    /// typed accessor agree with that refusal. Cookbook §2.3 6-bit field.
    var trust: Trust {
        // Cookbook §2.3: trust at bits 18–23.
        Trust(rawValue: Int(BitField.extractField(adjectiveBitmap, shift: 18, width: 6))) ?? .ambient
    }

    /// True when this row's graph contribution is owed a recalc.
    /// Cookbook §2.3 bit 26.
    ///
    /// Polarity is *obligation*, not state: true = recalc owed,
    /// false = no recalc owed. Expunge sets bit 26 on the target row and on
    /// the lineage siblings it admits (`expungeGated`); other writes persist
    /// the bitmap they are handed (row serialization, inbound sync of a
    /// peer's expunged row). Known divergence (BUG K-628): expunge is the only
    /// LocusKit writer that sets bit 26; a bitmap handed to a capture, or a
    /// drawer row received from a peer through the inbound seam, keeps the
    /// bit 26 it carries; no code path clears it.
    /// The design this bit is for: the dreaming pass clears it after it
    /// has reconciled the affected neighborhood (cookbook §9.5.1), so a
    /// set bit marks the dreaming recalc queue.
    var dreamingRecalcRequired: Bool {
        // Cookbook §2.3 bit 26.
        BitField.extractFlag(adjectiveBitmap, bit: 26)
    }

    /// True when a valid integrity seal exists for this row's current
    /// state. Cookbook §2.3 bit 27.
    ///
    /// Polarity: 1 = sealed (higher custody trust), 0 = unsealed (more
    /// recent / emergent, no seal computed). This is a cached
    /// *trust hint* only — the proof is the seal stored elsewhere; if
    /// the bit and the seal ever disagree, the seal is authoritative.
    /// Known divergence (BUG K-571): no LocusKit writer sets bit 27; a drawer
    /// row received from a peer through the inbound seam keeps the bit 27 it
    /// carries. The design this bit is for: strict mode stamps 1 at write;
    /// lazy mode stamps 0 at write and the dreaming pass flips it to 1 when
    /// the seal is computed, so unsealed rows would be the dreaming seal
    /// queue (`sealed == false`).
    var sealed: Bool {
        // Cookbook §2.3 bit 27.
        BitField.extractFlag(adjectiveBitmap, bit: 27)
    }
}
