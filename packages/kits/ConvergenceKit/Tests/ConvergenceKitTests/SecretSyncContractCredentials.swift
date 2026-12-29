// Shared test setup for the SecretSyncContractTests files: the transition-signer and fixture device credentials.
import Foundation
@testable import ConvergenceKit

func transitionSignerCredential() throws -> TrustedDeviceCredential {
    try TrustedDeviceCredential(
        deviceID: TrustedDeviceID(
            UUID(uuidString: "3AAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA")!
        ),
        credentialID: signerCredentialID,
        credentialVersion: 1,
        status: .active,
        signingPublicKey: SigningPublicKeyDescriptor(
            algorithmIdentifier: "opaque-transition-signature-suite",
            keyIdentifier: Data([0xB1]),
            publicKeyBytes: Data([0xB2])
        ),
        keyAgreementPublicKey: KeyAgreementPublicKeyDescriptor(
            algorithmIdentifier: "opaque-transition-agreement-suite",
            keyIdentifier: Data([0xB3]),
            publicKeyBytes: Data([0xB4])
        ),
        enrollmentProof: DeviceCredentialEnrollmentProof(
            challengeID: UUID(
                uuidString: "3EEEEEEE-EEEE-EEEE-EEEE-EEEEEEEEEEEE"
            )!,
            challengeBytes: Data([0xB5]),
            signingProofBytes: Data([0xB6]),
            keyAgreementProofBytes: Data([0xB7]),
            provenance: .trustedDevice(
                try TrustedDeviceEnrollmentAuthority(
                    credentialID: DeviceCredentialID(
                        UUID(uuidString: "F0000000-0000-0000-0000-000000000001")!
                    ),
                    signature: Data([0xB8])
                )
            )
        )
    )
}

func fixtureCredential(
    deviceUUID: String,
    credentialUUID: String,
    byte: UInt8,
    status: TrustedDeviceCredentialStatus = .active
) throws -> TrustedDeviceCredential {
    try TrustedDeviceCredential(
        deviceID: TrustedDeviceID(UUID(uuidString: deviceUUID)!),
        credentialID: DeviceCredentialID(UUID(uuidString: credentialUUID)!),
        credentialVersion: 1,
        status: status,
        signingPublicKey: SigningPublicKeyDescriptor(
            algorithmIdentifier: "opaque-fixture-signature-suite",
            keyIdentifier: Data([byte]),
            publicKeyBytes: Data([byte &+ 1])
        ),
        keyAgreementPublicKey: KeyAgreementPublicKeyDescriptor(
            algorithmIdentifier: "opaque-fixture-agreement-suite",
            keyIdentifier: Data([byte &+ 2]),
            publicKeyBytes: Data([byte &+ 3])
        ),
        enrollmentProof: DeviceCredentialEnrollmentProof(
            challengeID: UUID(
                uuidString: "4EEEEEEE-EEEE-EEEE-EEEE-EEEEEEEEEEEE"
            )!,
            challengeBytes: Data([byte &+ 4]),
            signingProofBytes: Data([byte &+ 5]),
            keyAgreementProofBytes: Data([byte &+ 6]),
            provenance: .trustedDevice(
                try TrustedDeviceEnrollmentAuthority(
                    credentialID: DeviceCredentialID(
                        UUID(uuidString: "F0000000-0000-0000-0000-000000000001")!
                    ),
                    signature: Data([byte &+ 7])
                )
            )
        )
    )
}
