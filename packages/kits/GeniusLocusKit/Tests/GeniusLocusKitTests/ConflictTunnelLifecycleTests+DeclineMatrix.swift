// ConflictTunnelLifecycleTests+DeclineMatrix.swift
// ConflictTunnelLifecycleTests: the pure decline matrix (suite declared in ConflictTunnelLifecycleTests.swift).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateML
@testable import GeniusLocusKit

extension ConflictTunnelLifecycleTests {

    // MARK: - Decline matrix (pure)

    @Test("decline matrix — every direction of the tier ordering")
    func declineMatrixDirections() {
        typealias Record = (tier: UInt8?, label: String)
        let t1UserReject: [Record] = [(1, "dcp: rule@1 result=x")]
        let t3Reject: [Record] = [(3, "tier3:value_divergence@1 score=0.8")]

        // HIGHER-tier rejection suppresses lower tiers of the pair —
        // a user who rejected the proof does not want the maybe.
        #expect(GeniusLocusKit.declineMatrixSuppresses(
            filingTier: 2, renewalIdentity: "tier2:word_exclusion@1",
            withdrawnRecords: t1UserReject))
        #expect(GeniusLocusKit.declineMatrixSuppresses(
            filingTier: 3, renewalIdentity: "tier3:value_divergence@1",
            withdrawnRecords: t1UserReject))
        // Same tier + same renewal key: durable (F14).
        #expect(GeniusLocusKit.declineMatrixSuppresses(
            filingTier: 1, renewalIdentity: "dcp: rule@1",
            withdrawnRecords: t1UserReject))
        // Same tier, version bump: renews (F15 / cue-version mirror).
        #expect(!GeniusLocusKit.declineMatrixSuppresses(
            filingTier: 1, renewalIdentity: "dcp: rule@2",
            withdrawnRecords: t1UserReject))
        #expect(!GeniusLocusKit.declineMatrixSuppresses(
            filingTier: 3, renewalIdentity: "tier3:value_divergence@2",
            withdrawnRecords: t3Reject))
        // LOWER-tier rejection never suppresses a higher tier: a
        // rejected lexical guess is not a rejection of a typed proof.
        #expect(!GeniusLocusKit.declineMatrixSuppresses(
            filingTier: 1, renewalIdentity: "dcp: rule@1",
            withdrawnRecords: t3Reject))
        #expect(!GeniusLocusKit.declineMatrixSuppresses(
            filingTier: 2, renewalIdentity: "tier2:word_exclusion@1",
            withdrawnRecords: t3Reject))
        // hunter:/foreign labels never enter the records (tier nil).
        #expect(GeniusLocusKit.rejectionTier(ofLabel: "hunter: value_divergence score=0.9") == nil)
        #expect(GeniusLocusKit.rejectionTier(ofLabel: "dcp: rule@1 result=x") == 1)
        #expect(GeniusLocusKit.rejectionTier(ofLabel: "tier2:word_exclusion@1 score=1") == 2)
        #expect(GeniusLocusKit.rejectionTier(ofLabel: "tier3:value_divergence@1 score=1") == 3)
    }

    /// A same-tier rejection matches the renewal identity exactly or as a
    /// space-delimited prefix, never as a bare string prefix: `cue@1` must
    /// not match a `cue@10` rejection.
    @Test("decline matrix — same-tier renewal boundary is exact")
    func declineMatrixRenewalBoundaryIsExact() {
        func suppresses(_ tier: UInt8, _ identity: String, _ label: String) -> Bool {
            GeniusLocusKit.declineMatrixSuppresses(
                filingTier: tier, renewalIdentity: identity, withdrawnRecords: [(tier, label)])
        }
        #expect(!suppresses(3, "tier3:cue@1", "tier3:cue@10 score=0.9"))
        #expect(suppresses(3, "tier3:cue@1", "tier3:cue@1 score=0.9"))
        #expect(suppresses(3, "tier3:cue@1", "tier3:cue@1"))
        #expect(suppresses(3, "tier3:cue@1", "tier3:cue@1 [locus-proposal:v1;replay=ab]"))
        #expect(!suppresses(1, "dcp: rule@1", "dcp: rule@10 result=x"))
    }

    /// A withdrawn record with no matrix tier (a foreign label family) never
    /// suppresses, even when its label carries the filing's renewal identity.
    @Test("decline matrix — a record with no tier never suppresses")
    func declineMatrixIgnoresUnknownTier() {
        #expect(!GeniusLocusKit.declineMatrixSuppresses(
            filingTier: 1, renewalIdentity: "dcp: rule@1",
            withdrawnRecords: [(nil, "dcp: rule@1 result=x")]))
    }
}
