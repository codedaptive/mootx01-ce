// Shared test setup for SecretSyncProtocolContractTests: the trust-snapshot fixture and its trust checks.
import Foundation
import Testing
@testable import ConvergenceKit

struct TrustSnapshotFixture {
    let first: TrustedDeviceCredential
    let second: TrustedDeviceCredential
    let firstTrust: DeviceTrustRecord
    let snapshot: ApprovedDeviceTrustSnapshot
    let group: GlobalTrustedGroupSnapshot
    let store: TrustStoreFake
}

func trustSnapshotFixture() throws -> TrustSnapshotFixture {
    let first = try trustedCredential(1)
    let second = try trustedCredential(2)
    let firstTrust = try trustRecord(for: first, byte: 0x21, epoch: 7)
    let secondTrust = try trustRecord(for: second, byte: 0x22, epoch: 7)
    let snapshot = try ApprovedDeviceTrustSnapshot(
        policyEpoch: 7,
        credentials: [second, first],
        trustRecords: [secondTrust, firstTrust]
    )
    let group = try GlobalTrustedGroupSnapshot(
        policyEpoch: 7,
        memberCredentialIDs: [second.credentialID, first.credentialID]
    )
    let trustSnapshot = try SecretSyncTrustSnapshot(
        approvedDevices: snapshot,
        globalTrustedGroup: group
    )
    return TrustSnapshotFixture(
        first: first,
        second: second,
        firstTrust: firstTrust,
        snapshot: snapshot,
        group: group,
        store: TrustStoreFake(snapshot: trustSnapshot)
    )
}

func expectExactTrustSnapshot(
    _ fixture: TrustSnapshotFixture
) async throws {
    #expect(fixture.snapshot.credentials.map(\.credentialID) == [
        fixture.first.credentialID,
        fixture.second.credentialID,
    ])
    #expect(
        fixture.snapshot.credential(for: fixture.first.credentialID)
            == fixture.first
    )
    #expect(
        fixture.snapshot.trustRecord(for: fixture.first.credentialID)
            == fixture.firstTrust
    )
    #expect(
        try await fixture.store.trustSnapshot().approvedDevices.credentials
            == fixture.snapshot.credentials
    )
    #expect(
        try await fixture.store.trustSnapshot()
            .globalTrustedGroup.memberCredentialIDs
            == [fixture.first.credentialID, fixture.second.credentialID]
    )
}

func expectFutureCredentialRejected(
    snapshot: ApprovedDeviceTrustSnapshot,
    futureCredential: TrustedDeviceCredential
) {
    do {
        _ = try SecretSyncTrustSnapshot(
            approvedDevices: snapshot,
            globalTrustedGroup: GlobalTrustedGroupSnapshot(
                policyEpoch: snapshot.policyEpoch,
                memberCredentialIDs: [futureCredential.credentialID]
            )
        )
        Issue.record("trusted group accepted an unapproved future credential")
    } catch let error as SecretSyncInterfaceError {
        #expect(error == .trustedGroupContainsUnapprovedCredential)
    } catch {
        Issue.record("unexpected trust snapshot error: \(error)")
    }
}

func expectMismatchedTrustRecordRejected(
    credential: TrustedDeviceCredential,
    otherDevice: TrustedDeviceID
) {
    do {
        let mismatched = try DeviceTrustRecord(
            recordDigest: digest(0x29),
            credentialDigest: digest(0x49),
            deviceID: otherDevice,
            credentialID: credential.credentialID,
            trustState: .trusted,
            effectivePolicyEpoch: 7
        )
        _ = try ApprovedDeviceTrustSnapshot(
            policyEpoch: 7,
            credentials: [credential],
            trustRecords: [mismatched]
        )
        Issue.record("trust snapshot accepted a mismatched device binding")
    } catch let error as SecretSyncInterfaceError {
        #expect(error == .trustRecordMismatch)
    } catch {
        Issue.record("unexpected trust-record error: \(error)")
    }
}

private func trustRecord(
    for credential: TrustedDeviceCredential,
    byte: UInt8,
    epoch: UInt64
) throws -> DeviceTrustRecord {
    try DeviceTrustRecord(
        recordDigest: digest(byte),
        credentialDigest: digest(byte &+ 0x20),
        deviceID: credential.deviceID,
        credentialID: credential.credentialID,
        trustState: .trusted,
        effectivePolicyEpoch: epoch
    )
}
