import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

// MARK: - ProposeFrame

/// Slots for the `propose` verb at the LocusKit substrate. Per spec § 7.8.3.
///
/// Distinct from `GeniusLocusKit.ProposeFrame`, which carries a Brain-layer
/// `ProposalKind` (String-based routing labels). This LocusKit type carries
/// a substrate-axis `ProposalKind` (Int-based, cookbook §2.4 bits 0–5).
/// The GLK boundary maps Brain-kind to substrate-kind at the
/// `mapBrainKindToSubstrate` translation point.
public struct ProposeFrame: Sendable {
    /// The row this proposal is about. Must be non-empty; Estate.propose
    /// throws LocusKitError.drawerNotFound if no drawer with this id exists.
    public var target: RowID
    /// Substrate-axis proposal kind (cookbook §2.4 bits 0–5).
    public var kind: ProposalKind
    /// Optional free-text justification.
    public var justification: String?
    /// Who or what confirms this proposal (cookbook §2.4 bits 12–17). Defaults
    /// to `.human` (raw 0), so a caller that omits it writes zero in those bits.
    public var confirmation: ProposalConfirmationSource
    /// What class of producer generated this proposal (cookbook §2.4 bits
    /// 18–23). Defaults to `.dreamingDaemon` (raw 0). Daemon-emitted proposals
    /// should set this to their true producer class so provenance reflects the
    /// producer rather than the zero default.
    public var generatedBy: ProposalGeneratedByClass
    /// Coarse confidence bucket for this proposal (cookbook §2.4 bits 24–29).
    /// Defaults to `.null` (raw 0).
    public var confidence: ProposalConfidenceBucket

    /// - Parameters:
    ///   - target: the row this proposal is about.
    ///   - kind: substrate-axis proposal kind.
    ///   - justification: optional free-text justification.
    ///   - confirmation: confirmation source (default `.human`).
    ///   - generatedBy: producer class (default `.dreamingDaemon`).
    ///   - confidence: confidence bucket (default `.null`).
    ///
    /// The three operational defaults are all raw 0, so a caller that omits
    /// them leaves those operational bits zero.
    public init(
        target: RowID,
        kind: ProposalKind,
        justification: String? = nil,
        confirmation: ProposalConfirmationSource = .human,
        generatedBy: ProposalGeneratedByClass = .dreamingDaemon,
        confidence: ProposalConfidenceBucket = .null
    ) {
        self.target = target
        self.kind = kind
        self.justification = justification
        self.confirmation = confirmation
        self.generatedBy = generatedBy
        self.confidence = confidence
    }
}
