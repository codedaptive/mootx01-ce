import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// `Proposal` operational value types per cookbook §2.4 ("Proposal
/// operational", 6-bit floor).
///
/// Five typed axes describe what a proposal proposes and how it was
/// generated. They pack into the low 30 bits of
/// `Proposal.operationalBitmap`:
///
/// ```
/// bits 0–5   ProposalKind                (contiguous, raws 0…8)
/// bits 6–11  ProposalTargetObjectType    (contiguous, raws 0…6)
/// bits 12–17 ProposalConfirmationSource  (contiguous, raws 0…3)
/// bits 18–23 ProposalGeneratedByClass    (contiguous, raws 0…4)
/// bits 24–29 ProposalConfidenceBucket    (scale-gapped, raws 0/8/16/32/48)
/// bits 30–63 reserved
/// ```
///
/// Pattern mirrors `KGFact+Operational.swift`: named-enum accessors
/// decode each axis from a single Int64 column with a safe fallback to
/// the zero case when an unrecognised raw value appears (including the
/// intentional scale-gap sentinels of the confidence bucket).
///
/// Unlike `KGFact` (a LocusKit-internal layout), the Proposal
/// operational layout *is* specified by cookbook §2.4, so `ProposalTests`
/// pins every raw value and field position to the cookbook table.
///
/// Each enum has its own file (`ProposalKind.swift`,
/// `ProposalTargetObjectType.swift`, `ProposalConfirmationSource.swift`,
/// `ProposalGeneratedByClass.swift`, `ProposalConfidenceBucket.swift`); this
/// file holds the `Proposal` accessors.

// MARK: - Proposal accessors

// Layout per cookbook §2.4 (low-to-high):
//   bits 0–5   ProposalKind                (6 bits, contiguous, raws 0…8)
//   bits 6–11  ProposalTargetObjectType    (6 bits, contiguous, raws 0…6)
//   bits 12–17 ProposalConfirmationSource  (6 bits, contiguous, raws 0…3)
//   bits 18–23 ProposalGeneratedByClass    (6 bits, contiguous, raws 0…4)
//   bits 24–29 ProposalConfidenceBucket    (6 bits, scale-gapped, 0/8/16/32/48)
// Unknown raw values fall back to the zero case of each axis, matching
// the `KGFact` operational accessors in `KGFact+Operational.swift`.
public extension Proposal {

    /// Decode bits 0–5 of `operationalBitmap` as a `ProposalKind`.
    /// Returns `.newTunnel` for unrecognised raw values (raws 9–63
    /// reserved).
    var proposalKind: ProposalKind {
        // Cookbook §2.4: proposal_kind at bits 0–5.
        ProposalKind(rawValue: Int(BitField.extractField(operationalBitmap, shift: 0, width: 6))) ?? .newTunnel
    }

    /// Decode bits 6–11 of `operationalBitmap` as a
    /// `ProposalTargetObjectType`. Returns `.drawer` for unrecognised
    /// raw values (raws 7–63 reserved).
    var targetObjectType: ProposalTargetObjectType {
        // Cookbook §2.4: target_object_type at bits 6–11.
        ProposalTargetObjectType(rawValue: Int(BitField.extractField(operationalBitmap, shift: 6, width: 6))) ?? .drawer
    }

    /// Decode bits 12–17 of `operationalBitmap` as a
    /// `ProposalConfirmationSource`. Returns `.human` for unrecognised
    /// raw values (raws 4–63 reserved).
    var confirmationSource: ProposalConfirmationSource {
        // Cookbook §2.4: confirmation_source at bits 12–17.
        ProposalConfirmationSource(rawValue: Int(BitField.extractField(operationalBitmap, shift: 12, width: 6))) ?? .human
    }

    /// Decode bits 18–23 of `operationalBitmap` as a
    /// `ProposalGeneratedByClass`. Returns `.dreamingDaemon` for
    /// unrecognised raw values (raws 5–63 reserved).
    var generatedByClass: ProposalGeneratedByClass {
        // Cookbook §2.4: generated_by_class at bits 18–23.
        ProposalGeneratedByClass(rawValue: Int(BitField.extractField(operationalBitmap, shift: 18, width: 6))) ?? .dreamingDaemon
    }

    /// Decode bits 24–29 of `operationalBitmap` as a
    /// `ProposalConfidenceBucket`. Returns `.null` for unrecognised
    /// raw values, including the intentionally-gapped scale sentinels.
    var confidenceBucket: ProposalConfidenceBucket {
        // Cookbook §2.4: confidence_bucket at bits 24–29.
        ProposalConfidenceBucket(rawValue: Int(BitField.extractField(operationalBitmap, shift: 24, width: 6))) ?? .null
    }

    /// Compose a proposal `operationalBitmap` from its four typed axes per
    /// cookbook §2.4 (kind 0–5, target object type 6–11, generated-by class
    /// 18–23, confidence bucket 24–29; confirmation source 12–17 is left at
    /// its zero case `.human` until a confirmation step runs). Field
    /// placement goes through the conformance-gated `BitField.writeField`
    /// primitive — never hand-rolled shift/mask math. No Swift kit calls this;
    /// the daemon sinks build `ProposeFrame`s for `Estate.propose`.
    static func composeOperational(
        kind: ProposalKind,
        targetObjectType: ProposalTargetObjectType,
        generatedBy: ProposalGeneratedByClass,
        confidence: ProposalConfidenceBucket
    ) -> Int64 {
        var bits: Int64 = 0
        bits = BitField.writeField(Int64(kind.rawValue), into: bits, shift: 0, width: 6)
        bits = BitField.writeField(Int64(targetObjectType.rawValue), into: bits, shift: 6, width: 6)
        bits = BitField.writeField(Int64(generatedBy.rawValue), into: bits, shift: 18, width: 6)
        bits = BitField.writeField(Int64(confidence.rawValue), into: bits, shift: 24, width: 6)
        return bits
    }
}
