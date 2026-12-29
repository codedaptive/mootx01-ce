// Shared test setup for the SecretSyncContractTests files: the enrolled and authority device credentials.
import Foundation
@testable import ConvergenceKit

func enrolledCredential() throws -> TrustedDeviceCredential {
    let signing = try SigningPublicKeyDescriptor(
        algorithmIdentifier: "opaque-signature-suite",
        keyIdentifier: Data([0x01]),
        publicKeyBytes: Data([0x10, 0x11])
    )
    let agreement = try KeyAgreementPublicKeyDescriptor(
        algorithmIdentifier: "opaque-agreement-suite",
        keyIdentifier: Data([0x02]),
        publicKeyBytes: Data([0x20, 0x21])
    )
    return try TrustedDeviceCredential(
        deviceID: TrustedDeviceID(
            UUID(uuidString: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA")!
        ),
        credentialID: DeviceCredentialID(
            UUID(uuidString: "BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB")!
        ),
        credentialVersion: 1,
        status: .active,
        signingPublicKey: signing,
        keyAgreementPublicKey: agreement,
        enrollmentProof: DeviceCredentialEnrollmentProof(
            challengeID: UUID(
                uuidString: "EEEEEEEE-EEEE-EEEE-EEEE-EEEEEEEEEEEE"
            )!,
            challengeBytes: Data([0x30]),
            signingProofBytes: Data([0x31]),
            keyAgreementProofBytes: Data([0x32]),
            provenance: .trustedDevice(
                try TrustedDeviceEnrollmentAuthority(
                    credentialID: DeviceCredentialID(
                        UUID(uuidString: "FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF")!
                    ),
                    signature: Data([0x33])
                )
            )
        )
    )
}

func authorityCredential() throws -> TrustedDeviceCredential {
    try TrustedDeviceCredential(
        deviceID: TrustedDeviceID(
            UUID(uuidString: "FAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA")!
        ),
        credentialID: DeviceCredentialID(
            UUID(uuidString: "FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF")!
        ),
        credentialVersion: 1,
        status: .active,
        signingPublicKey: SigningPublicKeyDescriptor(
            algorithmIdentifier: "opaque-authority-signature-suite",
            keyIdentifier: Data([0x91]),
            publicKeyBytes: Data([0x92])
        ),
        keyAgreementPublicKey: KeyAgreementPublicKeyDescriptor(
            algorithmIdentifier: "opaque-authority-agreement-suite",
            keyIdentifier: Data([0x93]),
            publicKeyBytes: Data([0x94])
        ),
        enrollmentProof: DeviceCredentialEnrollmentProof(
            challengeID: UUID(
                uuidString: "FEEEEEEE-EEEE-EEEE-EEEE-EEEEEEEEEEEE"
            )!,
            challengeBytes: Data([0x95]),
            signingProofBytes: Data([0x96]),
            keyAgreementProofBytes: Data([0x97]),
            provenance: .trustedDevice(
                try TrustedDeviceEnrollmentAuthority(
                    credentialID: DeviceCredentialID(
                        UUID(uuidString: "F0000000-0000-0000-0000-000000000001")!
                    ),
                    signature: Data([0x98])
                )
            )
        )
    )
}
