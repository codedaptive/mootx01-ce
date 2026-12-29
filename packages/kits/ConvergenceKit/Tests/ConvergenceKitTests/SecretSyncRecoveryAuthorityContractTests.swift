import Foundation
import Testing

@testable import ConvergenceKit

@Suite("SecretSync full-loss recovery authority")
struct SecretSyncRecoveryAuthorityContractTests {
    @Test("recovery descriptor binds separate agreement and authorization roles")
    func sevenElementRecoveryDescriptor() throws {
        let agreement = try KeyAgreementPublicKeyDescriptor(
            algorithmIdentifier: "mootx01.secret-recovery.hkdf-sha256-p256-agreement.v2",
            keyIdentifier: Data([0x01]),
            publicKeyBytes: Data([0x04]) + Data(repeating: 0x02, count: 64)
        )
        let authorization = try SigningPublicKeyDescriptor(
            algorithmIdentifier: "mootx01.secret-recovery.hkdf-sha256-p256-ecdsa-sha256-authorization.v2",
            keyIdentifier: Data([0x03]),
            publicKeyBytes: Data([0x04]) + Data(repeating: 0x05, count: 64)
        )

        let descriptor = try RecoveryRecipientDescriptor(
            recoveryRecipientID: UUID(
                uuidString: "A0000000-0000-0000-0000-000000000001"
            )!,
            keyAgreementPublicKey: agreement,
            authorizationSigningPublicKey: authorization
        )

        let values = try decodeSequence(descriptor.canonicalValue())
        #expect(values.count == 7)
        #expect(values[1] == Data(agreement.algorithmIdentifier.utf8))
        #expect(values[4] == Data(authorization.algorithmIdentifier.utf8))
        #expect(values[2] != values[5])
        #expect(values[3] != values[6])
    }

    @Test("challenge enforces nonce and half-open five-minute window")
    func challengeBounds() throws {
        let valid = try FullLossRecoveryChallenge(
            requestID: fixtureUUID(1),
            challengeID: fixtureUUID(2),
            sessionID: fixtureUUID(3),
            nonce: Data(repeating: 0xA0, count: 16),
            issuedAtMilliseconds: 1_000,
            expiresAtMilliseconds: 301_000
        )
        #expect(valid.isValid(atMilliseconds: 1_000))
        #expect(valid.isValid(atMilliseconds: 300_999))
        #expect(!valid.isValid(atMilliseconds: 301_000))
        #expect(!valid.isValid(atMilliseconds: 999))

        expectRecoveryError(.invalidNonce) {
            _ = try FullLossRecoveryChallenge(
                requestID: fixtureUUID(1),
                challengeID: fixtureUUID(2),
                sessionID: fixtureUUID(3),
                nonce: Data(repeating: 0xA0, count: 15),
                issuedAtMilliseconds: 1_000,
                expiresAtMilliseconds: 2_000
            )
        }
        expectRecoveryError(.invalidTimeWindow) {
            _ = try FullLossRecoveryChallenge(
                requestID: fixtureUUID(1),
                challengeID: fixtureUUID(2),
                sessionID: fixtureUUID(3),
                nonce: Data(repeating: 0xA0, count: 16),
                issuedAtMilliseconds: 1_000,
                expiresAtMilliseconds: 301_001
            )
        }
    }

    @Test("candidate semantics sort complete digest sets and reject duplicates")
    func candidateSemanticsAreExactSets() throws {
        let value = try FullLossRecoveryCandidateSemantics(
            scopeSnapshotDigest: digest(0x01),
            signedPolicyDigest: digest(0x02),
            sealedPayloadDigest: digest(0x03),
            recipientEnvelopeDigests: [digest(0x05), digest(0x04)],
            recoveryEnvelopeDigest: digest(0x06),
            purgeRequirementDigests: [digest(0x08), digest(0x07)],
            purgeReceiptDigests: [],
            credentialDigests: [digest(0x0A), digest(0x09)],
            trustRecordDigests: [digest(0x0C), digest(0x0B)]
        )
        let expectedRecipients = [try digest(0x04), try digest(0x05)]
        let expectedCredentials = [try digest(0x09), try digest(0x0A)]
        #expect(value.recipientEnvelopeDigests == expectedRecipients)
        #expect(value.credentialDigests == expectedCredentials)

        expectRecoveryError(.duplicateDigest) {
            _ = try FullLossRecoveryCandidateSemantics(
                scopeSnapshotDigest: digest(0x01),
                signedPolicyDigest: digest(0x02),
                sealedPayloadDigest: digest(0x03),
                recipientEnvelopeDigests: [digest(0x04)],
                recoveryEnvelopeDigest: digest(0x06),
                purgeRequirementDigests: [],
                purgeReceiptDigests: [],
                credentialDigests: [digest(0x09), digest(0x09)],
                trustRecordDigests: [digest(0x0B)]
            )
        }
    }

    @Test("recovery enrollment provenance cannot impersonate device authority")
    func typedEnrollmentProvenance() throws {
        let proof = try DeviceCredentialEnrollmentProof(
            challengeID: fixtureUUID(20),
            challengeBytes: Data([0x20]),
            signingProofBytes: Data([0x21]),
            keyAgreementProofBytes: Data([0x22]),
            provenance: .globalRecovery(
                GlobalRecoveryEnrollmentAuthority(
                    requestID: fixtureUUID(21),
                    recoveryRecipientID: fixtureUUID(22)
                )
            )
        )
        let document = try SecretSyncCanonicalEncoding.decode(
            proof.canonicalBytes(),
            expectedDomain: .deviceEnrollmentProof
        )
        #expect(document.fields.map(\.tag) == [1, 2, 3, 4, 6, 7])
        #expect(proof.trustedDeviceAuthority == nil)
        #expect(proof.globalRecoveryAuthority != nil)
    }
}

private func fixtureUUID(_ suffix: Int) -> UUID {
    UUID(
        uuidString: String(
            format: "A0000000-0000-0000-0000-%012d",
            suffix
        )
    )!
}

private func expectRecoveryError(
    _ expected: FullLossRecoveryContractError,
    _ operation: () throws -> Void
) {
    do {
        try operation()
        Issue.record("Expected recovery contract error")
    } catch let error as FullLossRecoveryContractError {
        #expect(error == expected)
    } catch {
        Issue.record("Unexpected error")
    }
}

private func decodeSequence(_ data: Data) throws -> [Data] {
    let bytes = [UInt8](data)
    guard bytes.count >= 2 else { throw RecoveryAuthorityTestError.invalid }
    let count = Int(bytes[0]) << 8 | Int(bytes[1])
    var cursor = 2
    var result: [Data] = []
    result.reserveCapacity(count)
    for _ in 0..<count {
        guard cursor + 4 <= bytes.count else {
            throw RecoveryAuthorityTestError.invalid
        }
        let length = Int(bytes[cursor]) << 24
            | Int(bytes[cursor + 1]) << 16
            | Int(bytes[cursor + 2]) << 8
            | Int(bytes[cursor + 3])
        cursor += 4
        guard cursor + length <= bytes.count else {
            throw RecoveryAuthorityTestError.invalid
        }
        result.append(Data(bytes[cursor..<(cursor + length)]))
        cursor += length
    }
    guard cursor == bytes.count else { throw RecoveryAuthorityTestError.invalid }
    return result
}
