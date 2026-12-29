import Foundation
import Testing
@testable import ConvergenceKit

extension SecretSyncContractTests {
    @Test("sealed payload and recipient envelopes expose only opaque bound bytes")
    func opaqueEnvelopeContracts() throws {
        let policyDigest = try digest(0x43)
        let snapshotDigest = try digest(0x44)
        let payload = try SealedPayload(
            recordDigest: try digest(0x45),
            scopeID: scopeID,
            scopeSnapshotDigest: snapshotDigest,
            policyEpoch: 2,
            policyDigest: policyDigest,
            generationID: generationID,
            formatVersion: 1,
            ciphertextBytes: Data([0x50, 0x51])
        )
        let recipient = try RecipientKeyEnvelope(
            recordDigest: try digest(0x46),
            scopeID: scopeID,
            scopeSnapshotDigest: snapshotDigest,
            policyEpoch: 2,
            policyDigest: policyDigest,
            generationID: generationID,
            recipientCredentialID: DeviceCredentialID(
                UUID(uuidString: "10000000-0000-0000-0000-000000000001")!
            ),
            formatVersion: 1,
            wrappedKeyBytes: Data([0x52, 0x53])
        )
        let recovery = try RecoveryEnvelope(
            recordDigest: try digest(0x47),
            scopeID: scopeID,
            scopeSnapshotDigest: snapshotDigest,
            policyEpoch: 2,
            policyDigest: policyDigest,
            generationID: generationID,
            recoveryRecipientID: UUID(
                uuidString: "20000000-0000-0000-0000-000000000001"
            )!,
            formatVersion: 1,
            wrappedKeyBytes: Data([0x54, 0x55])
        )

        #expect(payload.ciphertextBytes == Data([0x50, 0x51]))
        #expect(recipient.wrappedKeyBytes == Data([0x52, 0x53]))
        #expect(recovery.usage == .breakGlassRecoveryOnly)
        #expect(
            try recipient.canonicalBytes()
                != recovery.canonicalBytes()
        )
    }

    @Test("device trust is a policy-epoch record, not a transient slot")
    func deviceTrustRecordIsStable() throws {
        let record = try DeviceTrustRecord(
            recordDigest: try digest(0x48),
            credentialDigest: try digest(0x47),
            deviceID: TrustedDeviceID(
                UUID(uuidString: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA")!
            ),
            credentialID: DeviceCredentialID(
                UUID(uuidString: "BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB")!
            ),
            trustState: .trusted,
            effectivePolicyEpoch: 2
        )

        #expect(record.trustState == .trusted)
        #expect(record.effectivePolicyEpoch == 2)
    }
}
