// U5PolicyFixture: the freshness commitment and the head-CAS precondition built from a fixture.
@testable import ConvergenceKitCloudKitTestSupport
import CloudKit
@testable import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

extension U5PolicyFixture {
    static func commitment(_ fixture: U5PolicyFixture) throws
        -> SecretBootstrapFreshnessCommitment
    {
        try SecretBootstrapFreshnessCommitment(
            scopeID: fixture.entry.commit.scopeID,
            latestPolicyEpoch: fixture.entry.commit.policyEpoch,
            headCommitDigest: fixture.entry.commit.recordDigest,
            policyDigest: fixture.entry.commit.policyDigest
        )
    }

    static func precondition(
        _ fixture: U5PolicyFixture,
        expected: U5PolicyFixture?
    ) throws -> SecretPolicyAdvancePrecondition {
        try SecretPolicyAdvancePrecondition(
            expectedHead: try expected.map {
                try SecretPolicyStoreHead(
                    scopeID: $0.entry.commit.scopeID,
                    policyEpoch: $0.entry.commit.policyEpoch,
                    commitDigest: $0.entry.commit.recordDigest,
                    policyDigest: $0.entry.commit.policyDigest
                )
            },
            candidateEntry: fixture.entry,
            validatedSnapshot: fixture.snapshot
        )
    }
}
