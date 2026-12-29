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

    /// Decode bits 0–5 of `provenance` as a `SourceType`. Returns
    /// `.user` for unrecognised raw values (the neutral default per
    /// cookbook §2.5).
    var sourceType: SourceType {
        SourceType(rawValue: Int(BitField.extractField(provenance, shift: 0, width: 6))) ?? .user
    }

    /// Decode bits 6–11 of `provenance` as a `Channel`. Returns
    /// `.uiTyped` for unrecognised raw values (which includes the
    /// reserved-gap range 9–14, 17–63).
    var channel: Channel {
        Channel(rawValue: Int(BitField.extractField(provenance, shift: 6, width: 6))) ?? .uiTyped
    }

    /// Decode bits 12–17 of `provenance` as a `CaptureChannel`.
    /// Mirrors the operational-bitmap capture_channel field per cookbook
    /// §2.5. Returns `.typed` for unrecognised raw values.
    var provenanceCaptureChannel: CaptureChannel {
        CaptureChannel(rawValue: Int(BitField.extractField(provenance, shift: 12, width: 6))) ?? .typed
    }

    /// Decode bits 18–23 of `provenance` as a `Confirmation`.
    /// Returns `.unconfirmed` for unrecognised raw values so
    /// retrieval-layer filters that exclude unconfirmed content
    /// fail closed rather than open.
    var confirmation: Confirmation {
        Confirmation(rawValue: Int(BitField.extractField(provenance, shift: 18, width: 6))) ?? .unconfirmed
    }

    /// Decode bits 24–29 of `provenance` as a `Confidence`. Returns
    /// `.null` for unrecognised raw values (which includes the scale
    /// gaps between cookbook §2.5 raws 0/16/32/48/56).
    var confidence: Confidence {
        Confidence(rawValue: Int(BitField.extractField(provenance, shift: 24, width: 6))) ?? .null
    }

    /// Decode bits 30–35 of `provenance` as a `Sensitivity`. Returns
    /// `.normal` for unrecognised raw values, matching the
    /// estate-level default access posture. Mirrors the adjective
    /// sensitivity raws per cookbook §2.5. To gate access or visibility
    /// on the persisted tier, use `Sensitivity.failClosed(provenance:)`,
    /// which decodes these same bits fail-closed (unknown raw ->
    /// `.secret`); `Sensitivity.failClosed(raw:)` is the same rule on a
    /// raw already extracted.
    var sensitivity: Sensitivity {
        Sensitivity(rawValue: Int(BitField.extractField(provenance, shift: 30, width: 6))) ?? .normal
    }

    /// Decode bits 36–41 of `provenance` as an `EnrichmentStatus`.
    /// Returns `.none` for unrecognised raw values.
    var enrichmentStatus: EnrichmentStatus {
        EnrichmentStatus(rawValue: Int(BitField.extractField(provenance, shift: 36, width: 6))) ?? .none
    }

    /// Convenience predicate — true when the drawer has been
    /// reviewed and approved by the user (the highest-trust
    /// confirmation axis). Used by retrieval layers that only
    /// surface user-vetted content for agent action context.
    var isUserConfirmed: Bool { confirmation == .userConfirmed }
}
