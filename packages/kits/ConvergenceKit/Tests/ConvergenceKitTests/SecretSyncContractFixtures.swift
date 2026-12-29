// Shared test setup for the SecretSyncContractTests files: the contract-error check and the scope, recipient and policy-epoch builders.
import Foundation
import Testing
@testable import ConvergenceKit

func expectContractError(
    _ expected: SecretSyncContractError,
    _ operation: () throws -> Void
) {
    do {
        try operation()
        Issue.record("Expected \(expected)")
    } catch let error as SecretSyncContractError {
        #expect(error == expected)
    } catch {
        Issue.record("Unexpected error: \(error)")
    }
}

let scopeID = SecretScopeID(
    UUID(uuidString: "30000000-0000-0000-0000-000000000001")!
)
let rootRecordID = UUID(
    uuidString: "30000000-0000-0000-0000-000000000002"
)!
let generationID = SecretGenerationID(
    UUID(uuidString: "30000000-0000-0000-0000-000000000003")!
)
let signerCredentialID = DeviceCredentialID(
    UUID(uuidString: "30000000-0000-0000-0000-000000000004")!
)

func scopeSnapshot() throws -> SecretScopeSnapshot {
    try SecretScopeSnapshot(
        scopeID: scopeID,
        rootRecordID: rootRecordID,
        memberRecordIDs: [
            rootRecordID,
            UUID(uuidString: "30000000-0000-0000-0000-000000000005")!,
        ],
        snapshotDigest: digest(0x60)
    )
}

func recoveryRecipient() throws -> RecoveryRecipientDescriptor {
    try RecoveryRecipientDescriptor(
        recoveryRecipientID: UUID(
            uuidString: "20000000-0000-0000-0000-000000000001"
        )!,
        keyAgreementPublicKey: KeyAgreementPublicKeyDescriptor(
            algorithmIdentifier: RecoveryRecipientDescriptor
                .agreementAlgorithmIdentifier,
            keyIdentifier: Data([0x61]),
            publicKeyBytes: Data([0x04]) + Data(repeating: 0x62, count: 64)
        ),
        authorizationSigningPublicKey: SigningPublicKeyDescriptor(
            algorithmIdentifier: RecoveryRecipientDescriptor
                .authorizationSigningAlgorithmIdentifier,
            keyIdentifier: Data([0x63]),
            publicKeyBytes: Data([0x04]) + Data(repeating: 0x64, count: 64)
        )
    )
}

func policyEpoch() throws -> SecretPolicyEpoch {
    try SecretPolicyEpoch(
        epoch: 2,
        predecessorPolicyDigest: digest(0x63),
        scopeSnapshot: scopeSnapshot(),
        generationID: generationID,
        authorizedRecipientCredentialIDs: [
            DeviceCredentialID(
                UUID(uuidString: "10000000-0000-0000-0000-000000000001")!
            ),
        ],
        trustedDeviceRecordDigests: [digest(0x50), digest(0x51), digest(0x52)],
        recoveryRecipient: recoveryRecipient(),
        signerCredentialID: signerCredentialID
    )
}
