import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// `Association` operational value types per cookbook §2.4 ("Association
/// operational", empirical-dominant, 6-bit floor).
///
/// Three axes describe how an association formed and how it ages. They
/// pack into the low 20 bits of `Association.operationalBitmap`:
///
/// ```
/// bits 0–11   signal_sources_seen  (bitset — each bit independent)
/// bits 12–17  decay_class          (scale-gapped, raws 0/16/32/48)
/// bits 18–19  arity                (contiguous, raws 0/1)
/// bits 20–63  reserved
/// ```
///
/// Unlike the contiguous-field axes of `TunnelOperational` /
/// `ProposalOperational`, `signal_sources_seen` is a **bitset**: more
/// than one source can be set at once (a value with both the
/// co-recall and vector-similarity bits set holds both). It is therefore
/// surfaced as an `OptionSet` read off the masked low 12 bits, not as a
/// named-enum field extract. `decay_class` and `arity` are ordinary
/// fields decoded with `BitField.extractField` and a safe fallback to the
/// zero case, matching `TunnelOperational`.

// MARK: - Association accessors

// Layout per cookbook §2.4 (low-to-high):
//   bits 0–11   signal_sources_seen  (bitset, OptionSet over the low 12 bits)
//   bits 12–17  decay_class          (6 bits, scale-gapped, raws 0/16/32/48)
//   bits 18–19  arity                (2 bits, contiguous, raws 0/1)
// Unknown raw values fall back to the zero case of each field axis,
// matching the `Tunnel` operational accessors in `TunnelOperational.swift`.
public extension Association {

    /// Decode bits 0–11 of `operationalBitmap` as the set of signals that
    /// have contributed to this association. A bitset, so callers test
    /// membership (`signalSourcesSeen.contains(.coRecall)`); reserved bits
    /// 10–11 and all higher bits are masked off.
    var signalSourcesSeen: AssociationSignalSources {
        // Cookbook §2.4: signal_sources_seen bitset at bits 0–11.
        AssociationSignalSources(rawValue: operationalBitmap & AssociationSignalSources.mask)
    }

    /// Decode bits 12–17 of `operationalBitmap` as an
    /// `AssociationDecayClass`. Returns `.pinned` for unrecognised raw
    /// values, including the intentionally-gapped scale sentinels.
    var decayClass: AssociationDecayClass {
        // Cookbook §2.4: decay_class at bits 12–17.
        AssociationDecayClass(rawValue: Int(BitField.extractField(operationalBitmap, shift: 12, width: 6))) ?? .pinned
    }

    /// Decode bits 18–19 of `operationalBitmap` as an `AssociationArity`.
    /// Returns `.binary` for unrecognised raw values (raws 2–3 reserved).
    var arity: AssociationArity {
        // Cookbook §2.4: arity at bits 18–19.
        AssociationArity(rawValue: Int(BitField.extractField(operationalBitmap, shift: 18, width: 2))) ?? .binary
    }
}
