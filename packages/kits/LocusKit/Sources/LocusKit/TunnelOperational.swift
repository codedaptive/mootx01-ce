import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// Tunnel operational value types per
/// `docs/reference/GENIUSLOCUS_ARCHITECTURE_SPEC.md` Appendix A
/// and § 5.6.
///
/// Five typed axes describe a tunnel's relationship semantics and
/// operational state. `TunnelKind` is the relationship vocabulary
/// (10 cases). The remaining four enums — `TunnelDirection`,
/// `TunnelLifecycle`, `TunnelOriginClass`, `TunnelStrength` — are
/// the operational axes packed into the per-row `operationalBitmap`
/// Int64 column.
///
/// Pattern follows `Drawer+AdjectiveAccessors.swift` exactly: named-enum
/// accessors decode each axis from a single Int64 column with a
/// safe fallback when an unrecognised raw value appears. The fallback
/// is the zero case for direction, origin class and strength; lifecycle
/// is the exception and falls back to `.withdrawn` (LOCUSKIT_SPEC § B-8c).

// MARK: - Tunnel accessors

// Layout per spec § 5.6 (low-to-high):
//   bits 0–2   TunnelDirection    (3 bits, contiguous, 4 cases)
//   bits 3–5   TunnelLifecycle    (3 bits, contiguous, 4 cases)
//   bits 6–8   TunnelOriginClass  (3 bits, contiguous, 5 cases)
//   bits 9–11  TunnelStrength     (3 bits, scale-gapped, raws 0/2/4/6)
//   bit  12    has_inverse        (1 bit, exclusive)
//   bit  13    is_retired         (1 bit, exclusive — /recall-driven dreaming)
//   bit  14    is_endorsed        (1 bit — review ladder: a model
//              reviewer endorsed this still-PROPOSED tunnel. Endorsed is
//              NOT a lifecycle case; lifecycle stays .proposed and only
//              the user moves it to .active via respondToTunnel.)
//   bit  15    is_contested       (1 bit — review ladder: the ext
//              ledger holds BOTH a model endorsement and a model
//              objection. Genuine model disagreement — floats to the top
//              of its tier band in the review queue.)
//   bits 16–63 reserved
// Unknown raw values fall back to the zero case of direction, origin class and
// strength: direction reads `.directional`, origin class `.userExplicit` and
// strength `.weak`. Lifecycle is the exception: an undeclared raw (4-7) reads
// `.withdrawn`, never `.active`, and the decode never throws or rewrites the
// stored bitmap (LOCUSKIT_SPEC § B-8c). The `Drawer` adjective accessors in `Drawer+AdjectiveAccessors.swift`
// do not share this rule: they read an undeclared state as `.rejected` and an
// undeclared sensitivity as `.secret`.
public extension Tunnel {

    /// Decode bits 0–2 of `operationalBitmap` as a `TunnelDirection`.
    /// Returns `.directional` for unrecognised raw values.
    var direction: TunnelDirection {
        TunnelDirection(rawValue: Int(BitField.extractField(operationalBitmap, shift: 0, width: 3))) ?? .directional
    }

    /// Decode bits 3–5 of `operationalBitmap` as a `TunnelLifecycle`.
    /// Undeclared raws 4–7 return `.withdrawn`, never `.active` (LOCUSKIT_SPEC § B-8c).
    /// The decode never throws and does not rewrite the stored bitmap.
    var lifecycle: TunnelLifecycle {
        // Fail closed: `.withdrawn` is the declared case every active-only
        // reader already leaves out, so an undeclared raw cannot surface as
        // an active tunnel nobody confirmed.
        TunnelLifecycle(rawValue: Int(BitField.extractField(operationalBitmap, shift: 3, width: 3))) ?? .withdrawn
    }

    /// Decode bits 6–8 of `operationalBitmap` as a `TunnelOriginClass`.
    /// Returns `.userExplicit` for unrecognised raw values.
    var originClass: TunnelOriginClass {
        TunnelOriginClass(rawValue: Int(BitField.extractField(operationalBitmap, shift: 6, width: 3))) ?? .userExplicit
    }

    /// Decode bits 9–11 of `operationalBitmap` as a `TunnelStrength`.
    /// Returns `.weak` for unrecognised raw values (including the
    /// intentionally-gapped scale raws 1, 3, 5, 7).
    var strength: TunnelStrength {
        TunnelStrength(rawValue: Int(BitField.extractField(operationalBitmap, shift: 9, width: 3))) ?? .weak
    }

    /// Decode bit 12 of `operationalBitmap`. True when a paired
    /// inverse tunnel exists in the substrate, false otherwise.
    var hasInverse: Bool {
        BitField.extractFlag(operationalBitmap, bit: 12)
    }

    /// Bit 13 of `operationalBitmap` — retired flag.
    ///
    /// A retired tunnel is a dreamed tunnel whose two endpoints have not been
    /// co-recalled within the OMEGA reinforcement window (14 days). Retirement
    /// is REVERSIBLE: setting this bit suspends the tunnel from active reads
    /// (it is not a tombstone and not a hard delete); clearing it restores the
    /// tunnel. A later co-recall re-forms the association by proposing it again
    /// (§ 12.8: "a later co-recall re-forms it"). The bit is backed by
    /// `operationalBitmap`; there is NO Bool stored property (schema invariant).
    static let isRetiredBit: Int64 = 1 << 13

    /// True when this tunnel has been retired by the REM-OMEGA cycle.
    ///
    /// Computed from bit 13 of `operationalBitmap` — no Bool stored property.
    /// A retired tunnel is excluded from active tunnel reads (it is not a live
    /// graph edge) but remains in the substrate for audit and reversibility.
    var isRetired: Bool {
        operationalBitmap & Tunnel.isRetiredBit != 0
    }

    /// Bit 14 of `operationalBitmap` — endorsed flag (review ladder:
    /// Rejected / Proposed / Endorsed / Accepted).
    ///
    /// Set when a model reviewer endorses a `.proposed` tunnel via the GLK
    /// endorsement verb. Endorsed is deliberately NOT a `TunnelLifecycle`
    /// case: the tunnel remains `.proposed`, and edge activation stays
    /// human-authoritative — only `respondToTunnel(accept: true)` (the
    /// user path) moves lifecycle to `.active`. The endorsement ledger
    /// (who endorsed, when, under which tier lens) lives in `ext`; this
    /// bit is the cheap bitmap-tier filter over it.
    static let isEndorsedBit: Int64 = 1 << 14

    /// True when at least one model reviewer has endorsed this proposed
    /// tunnel. Computed from bit 14 of `operationalBitmap` — no Bool
    /// stored property (schema invariant).
    var isEndorsed: Bool {
        operationalBitmap & Tunnel.isEndorsedBit != 0
    }

    /// Bit 15 of `operationalBitmap` — contested flag (review ladder).
    ///
    /// Set when the `ext` ledger holds BOTH a model endorsement and a
    /// model objection for this tunnel: one model reviewer endorsed the
    /// claim and another rejected/objected. Genuine model disagreement is
    /// the most user-worthy queue position, so the review-queue ranking
    /// floats contested tunnels to the top of their tier band. The bit is
    /// backed by `operationalBitmap`; no Bool stored property.
    static let isContestedBit: Int64 = 1 << 15

    /// True when the ledger holds both a model endorsement and a model
    /// objection. Computed from bit 15 of `operationalBitmap` — no Bool
    /// stored property (schema invariant).
    var isContested: Bool {
        operationalBitmap & Tunnel.isContestedBit != 0
    }
}
