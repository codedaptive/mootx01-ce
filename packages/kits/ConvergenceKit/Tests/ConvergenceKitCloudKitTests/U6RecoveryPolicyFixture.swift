// U6RecoveryPolicyFixture: a post-validation recovery candidate for the CloudKit CAS tests.
@testable import ConvergenceKitCloudKitTestSupport
import CloudKit
@testable import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

/// Boundary fixture for CloudKit publication tests.
///
/// Core recovery tests separately prove that only the full validator can
/// construct the committed snapshot. This `@testable` fixture starts from that
/// post-validation shape so the CloudKit suite can isolate final-CAS timing,
/// cancellation, and one-shot behavior without duplicating cryptographic
/// verification fixtures.
struct U6RecoveryPolicyFixture: Sendable {
    let current: U5PolicyFixture
    let candidate: U5PolicyFixture
    let entry: SecretPolicyStoreEntry
    let snapshot: SecretControlSnapshot
    let precondition: SecretPolicyAdvancePrecondition

    static func make(
        issuedAtMilliseconds: UInt64 = 1_000,
        expiresAtMilliseconds: UInt64 = 2_000,
        candidateGenerationByte: UInt8 = 0x62
    ) throws -> U6RecoveryPolicyFixture {
        let current = try U5PolicyFixture.make(generationByte: 0x61)
        let candidate = try U5PolicyFixture.make(
            previous: current,
            generationByte: candidateGenerationByte
        )
        let entry = try U5PolicyFixture.entryWithRecoveryAuthorization(
            candidate,
            current: current,
            issuedAtMilliseconds: issuedAtMilliseconds,
            expiresAtMilliseconds: expiresAtMilliseconds
        )
        let snapshot = try SecretControlSnapshot(
            commit: entry.commit,
            records: entry.records.committedCopy(),
            trustedDeviceRecords: entry.trustRecords
        )
        let expected = try SecretPolicyStoreHead(
            scopeID: current.entry.commit.scopeID,
            policyEpoch: current.entry.commit.policyEpoch,
            commitDigest: current.entry.commit.recordDigest,
            policyDigest: current.entry.commit.policyDigest
        )
        let precondition = try SecretPolicyAdvancePrecondition(
            expectedHead: expected,
            candidateEntry: entry,
            validatedSnapshot: snapshot
        )
        return U6RecoveryPolicyFixture(
            current: current,
            candidate: candidate,
            entry: entry,
            snapshot: snapshot,
            precondition: precondition
        )
    }
}
