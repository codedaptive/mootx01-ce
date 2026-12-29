import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {

    /// Convert one read-only tier finding into digest-bound proposal metadata.
    /// Fresh full drawers are read only long enough to hash them and are never
    /// retained by the caller's analysis reference.
    ///
    /// - Parameter replayIdentity: The caller's identity for replaying this selection.
    func selectedConflictProposal(
        for finding: TierFinding,
        replayIdentity: String,
        in handle: EstateHandle
    ) async throws -> SelectedConflictProposal? {
        let estate = try estate(for: handle)
        let drawers = try await estate.hydrateBodies(ids: [finding.drawerA, finding.drawerB])
        let byID = Dictionary(uniqueKeysWithValues: drawers.map { ($0.id, $0) })
        guard let source = byID[finding.drawerA], let target = byID[finding.drawerB] else {
            return nil
        }
        let renewalIdentity: String
        switch finding.tier {
        case .typedProven:
            guard let ruleID = finding.ruleID, let ruleVersion = finding.ruleVersion,
                  finding.resultID != nil else { return nil }
            renewalIdentity = "\(Self.conflictProposalLabelPrefix)\(ruleID)@\(ruleVersion)"
        case .lexicalStructural:
            guard let cue = finding.cueKind else { return nil }
            renewalIdentity = "\(Self.tier2ProposalLabelPrefix)\(cue)@\(Self.conflictCueVersion)"
        case .lexicalValue:
            guard let cue = finding.cueKind else { return nil }
            renewalIdentity = "\(Self.tier3ProposalLabelPrefix)\(cue)@\(Self.conflictCueVersion)"
        }
        let digests = try AtomicConflictProposalRequest.digests(
            source: source, target: target, tier: UInt8(finding.tier.rawValue),
            renewalIdentity: renewalIdentity)
        // The bare renewal identity is a valid label and matches the decline
        // matrix without adding evidence text that could vary across replays.
        return .init(
            sourceDrawerID: source.id, targetDrawerID: target.id,
            pairKey: finding.pairKey, tier: UInt8(finding.tier.rawValue),
            renewalIdentity: renewalIdentity, label: renewalIdentity, replayIdentity: replayIdentity,
            sourceDigest: digests.sourceDigest, evidenceDigest: digests.evidenceDigest)
    }
}
