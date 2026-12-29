// Shared test setup for SecretSyncProtocolContractTests: key-custody fixtures and checks, and trusted-credential builders.
import Foundation
import Testing
@testable import ConvergenceKit

// Support file past 150 lines: fixtureUUID, signingDescriptor and agreementDescriptor
// must stay private (other SecretSync test files declare different ones), so the
// helpers that call them are kept together here.

struct KeyCustodyFixture {
    let credentialID: DeviceCredentialID
    let signingHandle: SigningPrivateKeyHandle
    let agreementHandle: KeyAgreementPrivateKeyHandle
    let signing: SigningCustodyFake
    let agreement: AgreementCustodyFake
}

func keyCustodyFixture() throws -> KeyCustodyFixture {
    let credentialID = fixtureCredentialID(1)
    let signingHandle = SigningPrivateKeyHandle(
        UUID(uuidString: "10000000-0000-0000-0000-000000000001")!
    )
    let agreementHandle = KeyAgreementPrivateKeyHandle(
        UUID(uuidString: "20000000-0000-0000-0000-000000000001")!
    )
    return KeyCustodyFixture(
        credentialID: credentialID,
        signingHandle: signingHandle,
        agreementHandle: agreementHandle,
        signing: SigningCustodyFake(
            credentialID: credentialID,
            handle: signingHandle,
            publicKey: try signingDescriptor(1)
        ),
        agreement: AgreementCustodyFake(
            credentialID: credentialID,
            handle: agreementHandle,
            publicKey: try agreementDescriptor(1)
        )
    )
}

func expectKeyCustodyLookups(
    _ fixture: KeyCustodyFixture
) async throws {
    #expect(
        try await fixture.signing.signingPublicCredential(
            for: fixture.credentialID
        ) == signingDescriptor(1)
    )
    #expect(
        try await fixture.agreement.keyAgreementPublicCredential(
            for: fixture.credentialID
        ) == agreementDescriptor(1)
    )
    #expect(
        try await fixture.signing.signingPrivateKeyHandle(
            for: fixture.credentialID
        ) == fixture.signingHandle
    )
    #expect(
        try await fixture.agreement.keyAgreementPrivateKeyHandle(
            for: fixture.credentialID
        ) == fixture.agreementHandle
    )
}

func expectKeyCustodyProofs(
    _ fixture: KeyCustodyFixture
) async throws {
    let signingRequest = try SigningProofOfPossessionRequest(
        credentialID: fixture.credentialID,
        privateKeyHandle: fixture.signingHandle,
        challengeID: fixtureUUID(11),
        challengeBytes: Data([0xA1])
    )
    let agreementRequest = try KeyAgreementProofOfPossessionRequest(
        credentialID: fixture.credentialID,
        privateKeyHandle: fixture.agreementHandle,
        challengeID: fixtureUUID(12),
        challengeBytes: Data([0xA2])
    )
    #expect(
        try await fixture.signing.proveSigningKeyPossession(signingRequest)
            == SigningProofOfPossessionResult(
                credentialID: fixture.credentialID,
                challengeID: signingRequest.challengeID,
                proofBytes: Data([0xB1])
            )
    )
    #expect(
        try await fixture.agreement.proveKeyAgreementKeyPossession(
            agreementRequest
        ) == KeyAgreementProofOfPossessionResult(
            credentialID: fixture.credentialID,
            challengeID: agreementRequest.challengeID,
            proofBytes: Data([0xB2])
        )
    )
}

private func fixtureUUID(_ suffix: Int) -> UUID {
    UUID(
        uuidString: String(
            format: "00000000-0000-0000-0000-%012d",
            suffix
        )
    )!
}

func fixtureCredentialID(_ suffix: Int) -> DeviceCredentialID {
    DeviceCredentialID(fixtureUUID(suffix))
}

private func signingDescriptor(
    _ byte: UInt8
) throws -> SigningPublicKeyDescriptor {
    try SigningPublicKeyDescriptor(
        algorithmIdentifier: "opaque-signing-suite",
        keyIdentifier: Data([byte]),
        publicKeyBytes: Data([byte, byte])
    )
}

private func agreementDescriptor(
    _ byte: UInt8
) throws -> KeyAgreementPublicKeyDescriptor {
    try KeyAgreementPublicKeyDescriptor(
        algorithmIdentifier: "opaque-agreement-suite",
        keyIdentifier: Data([byte &+ 0x40]),
        publicKeyBytes: Data([byte &+ 0x40, byte &+ 0x40])
    )
}

func trustedCredential(
    _ suffix: Int
) throws -> TrustedDeviceCredential {
    let byte = UInt8(suffix)
    return try TrustedDeviceCredential(
        deviceID: TrustedDeviceID(fixtureUUID(100 + suffix)),
        credentialID: fixtureCredentialID(suffix),
        credentialVersion: 1,
        status: .active,
        signingPublicKey: signingDescriptor(byte),
        keyAgreementPublicKey: agreementDescriptor(byte),
        enrollmentProof: DeviceCredentialEnrollmentProof(
            challengeID: fixtureUUID(200 + suffix),
            challengeBytes: Data([byte]),
            signingProofBytes: Data([byte &+ 1]),
            keyAgreementProofBytes: Data([byte &+ 2]),
            provenance: .trustedDevice(
                try TrustedDeviceEnrollmentAuthority(
                    credentialID: fixtureCredentialID(99),
                    signature: Data([byte &+ 3])
                )
            )
        )
    )
}

func policyEntryCredential(
    deviceID: TrustedDeviceID,
    credentialID: DeviceCredentialID,
    byte: UInt8,
    status: TrustedDeviceCredentialStatus = .active
) throws -> TrustedDeviceCredential {
    try TrustedDeviceCredential(
        deviceID: deviceID,
        credentialID: credentialID,
        credentialVersion: 1,
        status: status,
        signingPublicKey: signingDescriptor(byte),
        keyAgreementPublicKey: agreementDescriptor(byte),
        enrollmentProof: DeviceCredentialEnrollmentProof(
            challengeID: fixtureUUID(990 + Int(byte)),
            challengeBytes: Data([byte &+ 2]),
            signingProofBytes: Data([byte &+ 3]),
            keyAgreementProofBytes: Data([byte &+ 4]),
            provenance: .trustedDevice(
                try TrustedDeviceEnrollmentAuthority(
                    credentialID: fixtureCredentialID(99),
                    signature: Data([byte &+ 5])
                )
            )
        )
    )
}
