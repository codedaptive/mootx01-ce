import LocusKit

extension SelectedConflictProposal {
    /// The LocusKit filing request for this selection; LocusKit judges the
    /// pair's withdrawn records with GeniusLocusKit's decline matrix.
    var atomicRequest: AtomicConflictProposalRequest {
        .init(
            sourceDrawerID: sourceDrawerID,
            targetDrawerID: targetDrawerID,
            pairKey: pairKey,
            tier: tier,
            renewalIdentity: renewalIdentity,
            label: label,
            replayIdentity: replayIdentity,
            sourceDigest: sourceDigest,
            evidenceDigest: evidenceDigest,
            declineSuppresses: { tier, renewal, records in
                GeniusLocusKit.declineMatrixSuppresses(
                    filingTier: tier,
                    renewalIdentity: renewal,
                    withdrawnRecords: records)
            }
        )
    }
}
