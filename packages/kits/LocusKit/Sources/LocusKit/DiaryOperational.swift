import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// DiaryEntry operational value types per
/// `docs/reference/GENIUSLOCUS_ARCHITECTURE_SPEC.md` § 5.6.
///
/// Four typed axes describe a diary entry's event semantics and
/// operational state, packed into the per-row `operationalBitmap` Int64 column.
///
/// Pattern follows `TunnelOperational.swift` exactly: named-enum
/// accessors decode each axis from a single Int64 column with a
/// safe fallback to the zero case when an unrecognised raw value appears.

// MARK: - DiaryEntry operational accessors

// Layout per spec § 5.6 (low-to-high):
//   bits 0–3   DiaryEventClass      (4 bits, contiguous, 12 cases)
//   bits 4–6   DiarySeverity        (3 bits, scale-gapped, 0/2/4/6)
//   bits 7–9   DiaryActorClass      (3 bits, contiguous, 5 cases)
//   bits 10–12 DiaryBatchMembership (3 bits, contiguous, 4 cases)
//   bit  13    requiresFollowup     (1 bit, exclusive)
//   bits 14–63 reserved
//
public extension DiaryEntry {

    /// Decode bits 0–3 of `operationalBitmap` as a `DiaryEventClass`.
    /// Returns `.capture` for unrecognised raw values.
    var eventClass: DiaryEventClass {
        DiaryEventClass(rawValue: Int(BitField.extractField(operationalBitmap, shift: 0, width: 4))) ?? .capture
    }

    /// Decode bits 4–6 of `operationalBitmap` as a `DiarySeverity`.
    /// Returns `.trace` for unrecognised raw values (including
    /// the intentionally-gapped scale raws 1, 3, 5, 7).
    var severity: DiarySeverity {
        DiarySeverity(rawValue: Int(BitField.extractField(operationalBitmap, shift: 4, width: 3))) ?? .trace
    }

    /// Decode bits 7–9 of `operationalBitmap` as a `DiaryActorClass`.
    /// Returns `.user` for unrecognised raw values.
    var actorClass: DiaryActorClass {
        DiaryActorClass(rawValue: Int(BitField.extractField(operationalBitmap, shift: 7, width: 3))) ?? .user
    }

    /// Decode bits 10–12 of `operationalBitmap` as a `DiaryBatchMembership`.
    /// Returns `.standalone` for unrecognised raw values.
    var batchMembership: DiaryBatchMembership {
        DiaryBatchMembership(rawValue: Int(BitField.extractField(operationalBitmap, shift: 10, width: 3))) ?? .standalone
    }

    /// True when bit 13 is set — this entry requires a follow-up action.
    /// False (informational) by default.
    var requiresFollowup: Bool {
        BitField.extractFlag(operationalBitmap, bit: 13)
    }
}
