import Foundation
import CryptoKit
import Testing

@testable import ConvergenceKit

extension SecretSyncRecoveryAuthorityContractTests {
    @Test("recovery proof, intent, and candidate semantics have fixed vectors")
    func recoveryCanonicalVectorsAreFixed() throws {
        let fixture = try FullLossFixture.make()
        let authorization = try #require(
            fixture.prepared.entry.records.recoveryAuthorization
        )

        #expect(
            sha256Hex(
                try authorization.intent.candidateSemantics.canonicalBytes()
            ) == "096714a3d5ac30e8d139983b0be589c9f8edebc2a69a0e6297f6f4341a47443b"
        )
        #expect(
            sha256Hex(try authorization.intent.canonicalBytes())
                == "6ede9a5a69ac3d7c40d5639f690030b1d6511eaf230f7b6eeb9ded6b3b8466d8"
        )
        #expect(
            sha256Hex(try authorization.canonicalBytes())
                == "af4c81634e1b8dc9fc3fec2b6fc8d690d6ec12ed97dfff01e9dc71d5d03dacb5"
        )
    }

    @Test(
        "every intent transcript field changes the authorization input",
        arguments: (1...31).map(UInt16.init)
    )
    func everyIntentFieldIsBound(_ tag: UInt16) throws {
        let fixture = try FullLossFixture.make()
        let authorization = try #require(
            fixture.prepared.entry.records.recoveryAuthorization
        )
        let original = try authorization.intent.canonicalBytes()
        let mutated = try mutateCanonicalField(
            original,
            domain: .globalRecoveryTransitionIntent,
            tag: tag
        )

        #expect(mutated != original)
        #expect(sha256Hex(mutated) != sha256Hex(original))
    }

    @Test(
        "every candidate digest field changes the authorization input",
        arguments: (1...9).map(UInt16.init)
    )
    func everyCandidateDigestFieldIsBound(_ tag: UInt16) throws {
        let fixture = try FullLossFixture.make()
        let authorization = try #require(
            fixture.prepared.entry.records.recoveryAuthorization
        )
        let original = try authorization.intent.candidateSemantics
            .canonicalBytes()
        let mutated = try mutateCanonicalField(
            original,
            domain: .fullLossRecoveryCandidateSemantics,
            tag: tag
        )

        #expect(mutated != original)
        #expect(sha256Hex(mutated) != sha256Hex(original))
    }
}

private func sha256Hex(_ data: Data) -> String {
    SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
}

private func mutateCanonicalField(
    _ canonicalBytes: Data,
    domain: SecretSyncCanonicalDomain,
    tag: UInt16
) throws -> Data {
    let document = try SecretSyncCanonicalEncoding.decode(
        canonicalBytes,
        expectedDomain: domain
    )
    let fields = try document.fields.map { field -> SecretSyncCanonicalField in
        guard field.tag == tag else { return field }
        guard !field.value.isEmpty else {
            throw RecoveryAuthorityTestError.invalid
        }
        var value = field.value
        value[value.startIndex] ^= 0x01
        return SecretSyncCanonicalField(tag: field.tag, value: value)
    }
    guard fields.contains(where: { $0.tag == tag }) else {
        throw RecoveryAuthorityTestError.invalid
    }
    return try SecretSyncCanonicalEncoding.encode(domain: domain, fields: fields)
}
