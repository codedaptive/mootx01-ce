// Shared test setup for FullLossFixture: the device credentials and recovery descriptors FullLossFixture.make builds. The key-collision
// builders share the private descriptor helpers below, so they stay together past 150 lines.

import Foundation

@testable import ConvergenceKit

func normalCredential(
    device: Int,
    credential: Int,
    byte: UInt8
) throws -> TrustedDeviceCredential {
    try TrustedDeviceCredential(
        deviceID: TrustedDeviceID(fixtureUUID(device)),
        credentialID: DeviceCredentialID(fixtureUUID(credential)),
        credentialVersion: 1,
        status: .active,
        signingPublicKey: SigningPublicKeyDescriptor(
            algorithmIdentifier: "P256",
            keyIdentifier: Data([byte]),
            publicKeyBytes: Data([0x04]) + Data(repeating: byte, count: 64)
        ),
        keyAgreementPublicKey: KeyAgreementPublicKeyDescriptor(
            algorithmIdentifier: "P256",
            keyIdentifier: Data([byte &+ 1]),
            publicKeyBytes: Data([0x04])
                + Data(repeating: byte &+ 1, count: 64)
        ),
        enrollmentProof: DeviceCredentialEnrollmentProof(
            challengeID: fixtureUUID(credential + 100),
            challengeBytes: Data([byte &+ 2]),
            signingProofBytes: Data([byte &+ 3]),
            keyAgreementProofBytes: Data([byte &+ 4]),
            provenance: .trustedDevice(
                try TrustedDeviceEnrollmentAuthority(
                    credentialID: DeviceCredentialID(fixtureUUID(499)),
                    signature: Data([byte &+ 5])
                )
            )
        )
    )
}

func recoveryCredential(
    challenge: FullLossRecoveryChallenge,
    priorCredential: TrustedDeviceCredential,
    currentRecovery: RecoveryRecipientDescriptor,
    reuse: ReplacementCredentialReuse,
    keyCollision: GlobalKeyCollision?,
    signingPossessionProof: Data,
    agreementPossessionProof: Data,
    enrollmentChallengeBytes: Data?
) throws -> TrustedDeviceCredential {
    let deviceID = reuse == .deviceID
        ? priorCredential.deviceID
        : TrustedDeviceID(fixtureUUID(415))
    var signingPublicKey: SigningPublicKeyDescriptor
    switch reuse {
    case .signingKey:
        signingPublicKey = priorCredential.signingPublicKey
    case .signingFromPriorAgreement:
        signingPublicKey = try SigningPublicKeyDescriptor(
            algorithmIdentifier: "P256",
            keyIdentifier: priorCredential.keyAgreementPublicKey.keyIdentifier,
            publicKeyBytes: priorCredential.keyAgreementPublicKey.publicKeyBytes
        )
    case .none, .deviceID, .agreementKey:
        signingPublicKey = try SigningPublicKeyDescriptor(
            algorithmIdentifier: "P256",
            keyIdentifier: Data([0x57]),
            publicKeyBytes: Data([0x04]) + Data(repeating: 0x58, count: 64)
        )
    }
    var agreementPublicKey = try reuse == .agreementKey
        ? priorCredential.keyAgreementPublicKey
        : KeyAgreementPublicKeyDescriptor(
            algorithmIdentifier: "P256",
            keyIdentifier: Data([0x59]),
            publicKeyBytes: Data([0x04]) + Data(repeating: 0x5A, count: 64)
        )
    switch keyCollision {
    case .deviceSigningIdentifierWithCurrentRecoveryAgreement:
        signingPublicKey = try signingDescriptor(
            basedOn: signingPublicKey,
            keyIdentifier: currentRecovery.keyAgreementPublicKey.keyIdentifier
        )
    case .deviceSigningBytesWithCurrentRecoveryAuthorization:
        signingPublicKey = try signingDescriptor(
            basedOn: signingPublicKey,
            publicKeyBytes: currentRecovery.authorizationSigningPublicKey
                .publicKeyBytes
        )
    case .deviceAgreementIdentifierWithCurrentRecoveryAuthorization:
        agreementPublicKey = try agreementDescriptor(
            basedOn: agreementPublicKey,
            keyIdentifier: currentRecovery.authorizationSigningPublicKey
                .keyIdentifier
        )
    case .deviceAgreementBytesWithCurrentRecoveryAgreement:
        agreementPublicKey = try agreementDescriptor(
            basedOn: agreementPublicKey,
            publicKeyBytes: currentRecovery.keyAgreementPublicKey.publicKeyBytes
        )
    case .none, .recoveryAgreementIdentifierWithPriorDeviceSigning,
            .recoveryAgreementBytesWithPriorDeviceAgreement,
            .recoveryAuthorizationIdentifierWithPriorDeviceAgreement,
            .recoveryAuthorizationBytesWithPriorDeviceSigning,
            .recoveryAgreementIdentifierWithReplacementSigning,
            .recoveryAgreementBytesWithReplacementSigning,
            .recoveryAuthorizationIdentifierWithReplacementAgreement,
            .recoveryAuthorizationBytesWithReplacementAgreement:
        break
    }
    return try TrustedDeviceCredential(
        deviceID: deviceID,
        credentialID: DeviceCredentialID(fixtureUUID(416)),
        credentialVersion: 1,
        status: .active,
        signingPublicKey: signingPublicKey,
        keyAgreementPublicKey: agreementPublicKey,
        enrollmentProof: DeviceCredentialEnrollmentProof(
            challengeID: challenge.challengeID,
            challengeBytes: enrollmentChallengeBytes ?? challenge.nonce,
            signingProofBytes: signingPossessionProof,
            keyAgreementProofBytes: agreementPossessionProof,
            provenance: .globalRecovery(
                GlobalRecoveryEnrollmentAuthority(
                    requestID: challenge.requestID,
                    recoveryRecipientID: fixtureUUID(404)
                )
            )
        )
    )
}

func replacementRecoveryDescriptor(
    current: RecoveryRecipientDescriptor,
    priorCredential: TrustedDeviceCredential,
    replacementCredential: TrustedDeviceCredential,
    reuse: ReplacementRecoveryReuse,
    keyCollision: GlobalKeyCollision?
) throws -> RecoveryRecipientDescriptor {
    let recipientID = reuse == .recipientID
        ? current.recoveryRecipientID
        : fixtureUUID(413)
    var agreementPublicKey: KeyAgreementPublicKeyDescriptor
    switch reuse {
    case .agreementKey:
        agreementPublicKey = current.keyAgreementPublicKey
    case .agreementFromPriorAuthorization:
        agreementPublicKey = try KeyAgreementPublicKeyDescriptor(
            algorithmIdentifier: RecoveryRecipientDescriptor
                .agreementAlgorithmIdentifier,
            keyIdentifier: current.authorizationSigningPublicKey.keyIdentifier,
            publicKeyBytes: current.authorizationSigningPublicKey.publicKeyBytes
        )
    case .none, .recipientID, .authorizationKey,
            .authorizationFromPriorAgreement:
        agreementPublicKey = try KeyAgreementPublicKeyDescriptor(
            algorithmIdentifier: RecoveryRecipientDescriptor
                .agreementAlgorithmIdentifier,
            keyIdentifier: Data([0x61]),
            publicKeyBytes: Data([0x04]) + Data(repeating: 0x61, count: 64)
        )
    }
    var authorizationPublicKey: SigningPublicKeyDescriptor
    switch reuse {
    case .authorizationKey:
        authorizationPublicKey = current.authorizationSigningPublicKey
    case .authorizationFromPriorAgreement:
        authorizationPublicKey = try SigningPublicKeyDescriptor(
            algorithmIdentifier: RecoveryRecipientDescriptor
                .authorizationSigningAlgorithmIdentifier,
            keyIdentifier: current.keyAgreementPublicKey.keyIdentifier,
            publicKeyBytes: current.keyAgreementPublicKey.publicKeyBytes
        )
    case .none, .recipientID, .agreementKey,
            .agreementFromPriorAuthorization:
        authorizationPublicKey = try SigningPublicKeyDescriptor(
            algorithmIdentifier: RecoveryRecipientDescriptor
                .authorizationSigningAlgorithmIdentifier,
            keyIdentifier: Data([0x62]),
            publicKeyBytes: Data([0x04]) + Data(repeating: 0x62, count: 64)
        )
    }
    switch keyCollision {
    case .recoveryAgreementIdentifierWithPriorDeviceSigning:
        agreementPublicKey = try agreementDescriptor(
            basedOn: agreementPublicKey,
            keyIdentifier: priorCredential.signingPublicKey.keyIdentifier
        )
    case .recoveryAgreementBytesWithPriorDeviceAgreement:
        agreementPublicKey = try agreementDescriptor(
            basedOn: agreementPublicKey,
            publicKeyBytes: priorCredential.keyAgreementPublicKey.publicKeyBytes
        )
    case .recoveryAuthorizationIdentifierWithPriorDeviceAgreement:
        authorizationPublicKey = try signingDescriptor(
            basedOn: authorizationPublicKey,
            keyIdentifier: priorCredential.keyAgreementPublicKey.keyIdentifier
        )
    case .recoveryAuthorizationBytesWithPriorDeviceSigning:
        authorizationPublicKey = try signingDescriptor(
            basedOn: authorizationPublicKey,
            publicKeyBytes: priorCredential.signingPublicKey.publicKeyBytes
        )
    case .recoveryAgreementIdentifierWithReplacementSigning:
        agreementPublicKey = try agreementDescriptor(
            basedOn: agreementPublicKey,
            keyIdentifier: replacementCredential.signingPublicKey.keyIdentifier
        )
    case .recoveryAgreementBytesWithReplacementSigning:
        agreementPublicKey = try agreementDescriptor(
            basedOn: agreementPublicKey,
            publicKeyBytes: replacementCredential.signingPublicKey.publicKeyBytes
        )
    case .recoveryAuthorizationIdentifierWithReplacementAgreement:
        authorizationPublicKey = try signingDescriptor(
            basedOn: authorizationPublicKey,
            keyIdentifier: replacementCredential.keyAgreementPublicKey
                .keyIdentifier
        )
    case .recoveryAuthorizationBytesWithReplacementAgreement:
        authorizationPublicKey = try signingDescriptor(
            basedOn: authorizationPublicKey,
            publicKeyBytes: replacementCredential.keyAgreementPublicKey
                .publicKeyBytes
        )
    case .none, .deviceSigningIdentifierWithCurrentRecoveryAgreement,
            .deviceSigningBytesWithCurrentRecoveryAuthorization,
            .deviceAgreementIdentifierWithCurrentRecoveryAuthorization,
            .deviceAgreementBytesWithCurrentRecoveryAgreement:
        break
    }
    return try RecoveryRecipientDescriptor(
        recoveryRecipientID: recipientID,
        keyAgreementPublicKey: agreementPublicKey,
        authorizationSigningPublicKey: authorizationPublicKey
    )
}

private func signingDescriptor(
    basedOn descriptor: SigningPublicKeyDescriptor,
    keyIdentifier: Data? = nil,
    publicKeyBytes: Data? = nil
) throws -> SigningPublicKeyDescriptor {
    try SigningPublicKeyDescriptor(
        algorithmIdentifier: descriptor.algorithmIdentifier,
        keyIdentifier: keyIdentifier ?? descriptor.keyIdentifier,
        publicKeyBytes: publicKeyBytes ?? descriptor.publicKeyBytes
    )
}

private func agreementDescriptor(
    basedOn descriptor: KeyAgreementPublicKeyDescriptor,
    keyIdentifier: Data? = nil,
    publicKeyBytes: Data? = nil
) throws -> KeyAgreementPublicKeyDescriptor {
    try KeyAgreementPublicKeyDescriptor(
        algorithmIdentifier: descriptor.algorithmIdentifier,
        keyIdentifier: keyIdentifier ?? descriptor.keyIdentifier,
        publicKeyBytes: publicKeyBytes ?? descriptor.publicKeyBytes
    )
}

func recoveryDescriptor(
    id: Int,
    agreementByte: UInt8,
    signingByte: UInt8
) throws -> RecoveryRecipientDescriptor {
    try RecoveryRecipientDescriptor(
        recoveryRecipientID: fixtureUUID(id),
        keyAgreementPublicKey: KeyAgreementPublicKeyDescriptor(
            algorithmIdentifier: RecoveryRecipientDescriptor
                .agreementAlgorithmIdentifier,
            keyIdentifier: Data([agreementByte]),
            publicKeyBytes: Data([0x04])
                + Data(repeating: agreementByte, count: 64)
        ),
        authorizationSigningPublicKey: SigningPublicKeyDescriptor(
            algorithmIdentifier: RecoveryRecipientDescriptor
                .authorizationSigningAlgorithmIdentifier,
            keyIdentifier: Data([signingByte]),
            publicKeyBytes: Data([0x04])
                + Data(repeating: signingByte, count: 64)
        )
    )
}

private func fixtureUUID(_ suffix: Int) -> UUID {
    UUID(
        uuidString: String(
            format: "A0000000-0000-0000-0000-%012d",
            suffix
        )
    )!
}
