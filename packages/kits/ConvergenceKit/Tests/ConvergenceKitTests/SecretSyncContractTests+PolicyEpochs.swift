import Foundation
import Testing
@testable import ConvergenceKit

extension SecretSyncContractTests {
    @Test("scope snapshots and recipient sets are exact, sorted, and duplicate-free")
    func exactScopeAndRecipientSnapshots() throws {
        let memberA = UUID(uuidString: "00000000-0000-0000-0000-000000000001")!
        let memberB = UUID(uuidString: "00000000-0000-0000-0000-000000000002")!
        let snapshotDigest = try digest(0x40)
        let forward = try SecretScopeSnapshot(
            scopeID: scopeID,
            rootRecordID: rootRecordID,
            memberRecordIDs: [memberA, memberB],
            snapshotDigest: snapshotDigest
        )
        let reverse = try SecretScopeSnapshot(
            scopeID: scopeID,
            rootRecordID: rootRecordID,
            memberRecordIDs: [memberB, memberA],
            snapshotDigest: snapshotDigest
        )

        #expect(forward.memberRecordIDs == [memberA, memberB])
        #expect(try forward.canonicalBytes() == reverse.canonicalBytes())

        expectContractError(.duplicateIdentifier(field: "memberRecordIDs")) {
            _ = try SecretScopeSnapshot(
                scopeID: scopeID,
                rootRecordID: rootRecordID,
                memberRecordIDs: [memberA, memberA],
                snapshotDigest: snapshotDigest
            )
        }
        expectContractError(.emptySet(field: "memberRecordIDs")) {
            _ = try SecretScopeSnapshot(
                scopeID: scopeID,
                rootRecordID: rootRecordID,
                memberRecordIDs: [],
                snapshotDigest: snapshotDigest
            )
        }
    }

    @Test("policy epochs are monotonic immutable snapshots with recovery separated")
    func immutablePolicyEpochs() throws {
        let snapshot = try scopeSnapshot()
        let recipientA = DeviceCredentialID(
            UUID(uuidString: "10000000-0000-0000-0000-000000000001")!
        )
        let recipientB = DeviceCredentialID(
            UUID(uuidString: "10000000-0000-0000-0000-000000000002")!
        )
        let recovery = try recoveryRecipient()
        let predecessor = try digest(0x41)

        let forward = try SecretPolicyEpoch(
            epoch: 2,
            predecessorPolicyDigest: predecessor,
            scopeSnapshot: snapshot,
            generationID: generationID,
            authorizedRecipientCredentialIDs: [recipientA, recipientB],
            trustedDeviceRecordDigests: [digest(0x49)],
            recoveryRecipient: recovery,
            signerCredentialID: signerCredentialID
        )
        let reverse = try SecretPolicyEpoch(
            epoch: 2,
            predecessorPolicyDigest: predecessor,
            scopeSnapshot: snapshot,
            generationID: generationID,
            authorizedRecipientCredentialIDs: [recipientB, recipientA],
            trustedDeviceRecordDigests: [digest(0x49)],
            recoveryRecipient: recovery,
            signerCredentialID: signerCredentialID
        )

        #expect(forward.authorizedRecipientCredentialIDs == [recipientA, recipientB])
        #expect(try forward.canonicalBytes() == reverse.canonicalBytes())
        #expect(
            !forward.authorizedRecipientCredentialIDs.contains(
                DeviceCredentialID(
                    UUID(uuidString: "10000000-0000-0000-0000-000000000003")!
                )
            )
        )

        expectContractError(.duplicateIdentifier(field: "authorizedRecipientCredentialIDs")) {
            _ = try SecretPolicyEpoch(
                epoch: 2,
                predecessorPolicyDigest: predecessor,
                scopeSnapshot: snapshot,
                generationID: generationID,
                authorizedRecipientCredentialIDs: [recipientA, recipientA],
                trustedDeviceRecordDigests: [digest(0x49)],
                recoveryRecipient: recovery,
                signerCredentialID: signerCredentialID
            )
        }
        expectContractError(.recoveryRecipientIsRoutineRecipient) {
            _ = try SecretPolicyEpoch(
                epoch: 2,
                predecessorPolicyDigest: predecessor,
                scopeSnapshot: snapshot,
                generationID: generationID,
                authorizedRecipientCredentialIDs: [
                    DeviceCredentialID(recovery.recoveryRecipientID),
                ],
                trustedDeviceRecordDigests: [digest(0x49)],
                recoveryRecipient: recovery,
                signerCredentialID: signerCredentialID
            )
        }
    }

    @Test("policy epoch shape rejects zero and invalid predecessor relationships")
    func policyEpochShapeFailsClosed() throws {
        let snapshot = try scopeSnapshot()
        let recipient = DeviceCredentialID(
            UUID(uuidString: "10000000-0000-0000-0000-000000000001")!
        )

        expectContractError(.invalidPolicyEpoch) {
            _ = try SecretPolicyEpoch(
                epoch: 0,
                predecessorPolicyDigest: nil,
                scopeSnapshot: snapshot,
                generationID: generationID,
                authorizedRecipientCredentialIDs: [recipient],
                trustedDeviceRecordDigests: [digest(0x49)],
                recoveryRecipient: nil,
                signerCredentialID: signerCredentialID
            )
        }
        expectContractError(.missingPredecessor) {
            _ = try SecretPolicyEpoch(
                epoch: 2,
                predecessorPolicyDigest: nil,
                scopeSnapshot: snapshot,
                generationID: generationID,
                authorizedRecipientCredentialIDs: [recipient],
                trustedDeviceRecordDigests: [digest(0x49)],
                recoveryRecipient: nil,
                signerCredentialID: signerCredentialID
            )
        }
        expectContractError(.unexpectedPredecessor) {
            _ = try SecretPolicyEpoch(
                epoch: 1,
                predecessorPolicyDigest: try digest(0x42),
                scopeSnapshot: snapshot,
                generationID: generationID,
                authorizedRecipientCredentialIDs: [recipient],
                trustedDeviceRecordDigests: [digest(0x49)],
                recoveryRecipient: nil,
                signerCredentialID: signerCredentialID
            )
        }
    }

    @Test("validating Codable cannot bypass epoch invariants")
    func policyCodableRejectsMalformedState() throws {
        let policy = try policyEpoch()
        let valid = try JSONEncoder().encode(policy)
        var object = try #require(
            JSONSerialization.jsonObject(with: valid) as? [String: Any]
        )
        object["epoch"] = 0
        let malformed = try JSONSerialization.data(withJSONObject: object)

        #expect(throws: (any Error).self) {
            _ = try JSONDecoder().decode(SecretPolicyEpoch.self, from: malformed)
        }
    }
}
