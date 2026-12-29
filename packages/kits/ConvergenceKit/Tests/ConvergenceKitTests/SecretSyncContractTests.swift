import Foundation
import Testing
@testable import ConvergenceKit

@Suite("SecretSync contract")
struct SecretSyncContractTests {
    @Test("stable security identifiers round-trip without HLC slot vocabulary")
    func stableIdentifiersRoundTrip() throws {
        let deviceID = TrustedDeviceID(UUID(uuidString: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA")!)
        let credentialID = DeviceCredentialID(UUID(uuidString: "BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB")!)
        let scopeID = SecretScopeID(UUID(uuidString: "CCCCCCCC-CCCC-CCCC-CCCC-CCCCCCCCCCCC")!)
        let generationID = SecretGenerationID(UUID(uuidString: "DDDDDDDD-DDDD-DDDD-DDDD-DDDDDDDDDDDD")!)

        let encoded = try JSONEncoder().encode([deviceID.rawValue, credentialID.rawValue, scopeID.rawValue, generationID.rawValue])
        let decoded = try JSONDecoder().decode([UUID].self, from: encoded)

        #expect(decoded == [deviceID.rawValue, credentialID.rawValue, scopeID.rawValue, generationID.rawValue])
    }

    @Test("signing and key-agreement roles are distinct and cannot reuse one key")
    func credentialKeyRolesAreDistinct() throws {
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
        let proof = try DeviceCredentialEnrollmentProof(
            challengeID: UUID(uuidString: "EEEEEEEE-EEEE-EEEE-EEEE-EEEEEEEEEEEE")!,
            challengeBytes: Data([0x30]),
            signingProofBytes: Data([0x31]),
            keyAgreementProofBytes: Data([0x32]),
            provenance: .trustedDevice(
                try TrustedDeviceEnrollmentAuthority(
                    credentialID: DeviceCredentialID(UUID(uuidString: "FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF")!),
                    signature: Data([0x33])
                )
            )
        )

        let credential = try TrustedDeviceCredential(
            deviceID: TrustedDeviceID(UUID(uuidString: "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA")!),
            credentialID: DeviceCredentialID(UUID(uuidString: "BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB")!),
            credentialVersion: 1,
            status: .active,
            signingPublicKey: signing,
            keyAgreementPublicKey: agreement,
            enrollmentProof: proof
        )

        #expect(credential.signingPublicKey.keyIdentifier == Data([0x01]))
        #expect(credential.keyAgreementPublicKey.keyIdentifier == Data([0x02]))

        let reusedAgreement = try KeyAgreementPublicKeyDescriptor(
            algorithmIdentifier: "opaque-agreement-suite",
            keyIdentifier: signing.keyIdentifier,
            publicKeyBytes: signing.publicKeyBytes
        )
        expectContractError(.keyRoleReuse) {
            _ = try TrustedDeviceCredential(
                deviceID: credential.deviceID,
                credentialID: credential.credentialID,
                credentialVersion: 1,
                status: .active,
                signingPublicKey: signing,
                keyAgreementPublicKey: reusedAgreement,
                enrollmentProof: proof
            )
        }
    }

    @Test("opaque record digests are exactly 32 bytes")
    func digestWidthIsFixed() throws {
        let bytes = Data(repeating: 0xAB, count: SecretRecordDigest.byteCount)
        let digest = try SecretRecordDigest(bytes: bytes)
        #expect(digest.bytes == bytes)

        expectContractError(.invalidDigestLength(actual: 31)) {
            _ = try SecretRecordDigest(bytes: Data(repeating: 0xAB, count: 31))
        }
    }
}
