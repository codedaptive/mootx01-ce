import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// `LearnedReference` operational value types per cookbook § 2.4
/// ("LearnedReference operational", temporal-dominant, 6-bit floor).
///
/// Four axes describe how a learned reference refreshes, how stale it has
/// grown, how it was acquired, and where it came from. They pack into the
/// low 19 bits of `LearnedReference.operationalBitmap`:
///
/// ```
/// bits 0–5    refresh_policy   (scale-gapped, raws 0/16/24/32/48/56)
/// bits 6–11   drift_severity   (scale-gapped, raws 0/16/32/48)
/// bit  12     mode             (1 bit, 0=byReference 1=byIngestion)
/// bits 13–18  source           (contiguous, raws 0…5)
/// bits 19–63  reserved
/// ```
///
/// Pattern mirrors `KGFact+Operational` /`AssociationOperational`:
/// named-enum accessors decode each axis from a single Int64 column with a
/// safe fallback to the zero case when an unrecognised raw value appears
/// (including the intentional scale-gap sentinels).

// MARK: - LearnedReference accessors

// Layout per cookbook § 2.4 (low-to-high):
//   bits 0–5    refresh_policy   (6 bits, scale-gapped, raws 0/16/24/32/48/56)
//   bits 6–11   drift_severity   (6 bits, scale-gapped, raws 0/16/32/48)
//   bit  12     mode             (1 bit, 0=byReference 1=byIngestion)
//   bits 13–18  source           (6 bits, contiguous, raws 0…5)
// Unknown raw values fall back to the zero case of each field axis,
// matching the `KGFact` / `Association` operational accessors.
public extension LearnedReference {

    /// Decode bits 0–5 of `operationalBitmap` as a `RefreshPolicy`.
    /// Returns `.none` for unrecognised raws, including the scale-gap
    /// sentinels.
    var refreshPolicy: RefreshPolicy {
        // Cookbook § 2.4: refresh_policy at bits 0–5.
        RefreshPolicy(rawValue: Int(BitField.extractField(operationalBitmap, shift: 0, width: 6))) ?? .none
    }

    /// Decode bits 6–11 of `operationalBitmap` as a `DriftSeverity`.
    /// Returns `.none` for unrecognised raws, including the scale-gap
    /// sentinels.
    var driftSeverity: DriftSeverity {
        // Cookbook § 2.4: drift_severity at bits 6–11.
        DriftSeverity(rawValue: Int(BitField.extractField(operationalBitmap, shift: 6, width: 6))) ?? .none
    }

    /// Decode bit 12 of `operationalBitmap` as a `LearnMode`. Bit clear =
    /// `.byReference`, bit set = `.byIngestion`.
    var mode: LearnMode {
        // Cookbook § 2.4: mode at bit 12.
        BitField.extractFlag(operationalBitmap, bit: 12) ? .byIngestion : .byReference
    }

    /// Decode bits 13–18 of `operationalBitmap` as a `LearnedReferenceSource`.
    /// Returns `.user` for unrecognised raws (raws 6–63 reserved).
    var acquisitionSource: LearnedReferenceSource {
        // Cookbook § 2.4: source at bits 13–18.
        LearnedReferenceSource(rawValue: Int(BitField.extractField(operationalBitmap, shift: 13, width: 6))) ?? .user
    }
}
