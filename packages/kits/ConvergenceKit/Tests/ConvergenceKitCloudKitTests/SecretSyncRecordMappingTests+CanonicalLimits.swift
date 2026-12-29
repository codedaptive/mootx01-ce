// SecretSync CloudKit record mapping tests: record size limit and hand-built canonical semantics.
import CloudKit
import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

extension SecretSyncRecordMappingTests {
    @Test("canonical payloads retain a margin below CloudKit's 1 MB record limit")
    func cloudKitRecordLimitFailsClosed() throws {
        let oversizedBytes = try SecretSyncCanonicalEncoding.encode(
            domain: .sealedPayload,
            fields: U4CanonicalFixture.fields(for: .sealedPayload).map { field in
                field.tag == 7
                    ? SecretSyncCanonicalField(
                        tag: 7,
                        value: Data(
                            repeating: 0xAA,
                            count: SecretSyncCloudKitImmutableRecord.maximumCanonicalByteCount
                        )
                    )
                    : field
            }
        )
        let digester = U4TestDigester()

        #expect(throws: SecretSyncCloudKitError.recordTooLarge) {
            _ = try SecretSyncCloudKitImmutableRecord(
                type: .sealedPayload,
                digest: digester.digest(canonicalBytes: oversizedBytes),
                canonicalBytes: oversizedBytes,
                digester: digester
            )
        }
    }

    @Test("hand-built canonical bytes cannot bypass core semantic contracts")
    func handBuiltCanonicalSemanticsFailClosed() throws {
        let zeroEpoch = Data(repeating: 0, count: 8)
        let identifier = U4CanonicalFixture.uuidBytesForTesting(0x21)
        let digest11 = try U4CanonicalFixture.digest(0x11).bytes
        let digest12 = try U4CanonicalFixture.digest(0x12).bytes

        let invalidDocuments: [(SecretSyncCloudKitRecordType, Data)] = [
            (
                .deviceCredential,
                try U4CanonicalFixture.bytes(
                    for: .deviceCredential,
                    replacing: .init(tag: 3, value: Data([0, 0]))
                )
            ),
            (
                .deviceTrustRecord,
                try U4CanonicalFixture.bytes(
                    for: .deviceTrustRecord,
                    replacing: .init(tag: 5, value: zeroEpoch)
                )
            ),
            (
                .policyEpoch,
                try U4CanonicalFixture.bytes(
                    for: .policyEpoch,
                    replacing: .init(tag: 1, value: Data([0, 2]))
                )
            ),
            (
                .policyEpoch,
                try SecretSyncCanonicalEncoding.encode(
                    domain: .secretPolicyEpoch,
                    fields: U4CanonicalFixture.fields(for: .policyEpoch) + [
                        .init(tag: 3, value: digest11),
                    ]
                )
            ),
            (
                .scopeSnapshot,
                try U4CanonicalFixture.bytes(
                    for: .scopeSnapshot,
                    replacing: .init(
                        tag: 3,
                        value: U4CanonicalFixture.sequenceBytesForTesting([
                            identifier, identifier,
                        ])
                    )
                )
            ),
            (
                .purgeRequirement,
                try U4CanonicalFixture.bytes(
                    for: .purgeRequirement,
                    replacing: .init(
                        tag: 7,
                        value: U4CanonicalFixture.sequenceBytesForTesting([
                            Data("Private Project Title".utf8),
                        ])
                    )
                )
            ),
            (
                .transitionCommit,
                try U4CanonicalFixture.bytes(
                    for: .transitionCommit,
                    replacing: .init(
                        tag: 8,
                        value: U4CanonicalFixture.sequenceBytesForTesting([
                            digest12, digest11,
                        ])
                    )
                )
            ),
            (
                .sealedPayload,
                try U4CanonicalFixture.bytes(
                    for: .sealedPayload,
                    replacing: .init(tag: 6, value: Data([0, 2]))
                )
            ),
        ]
        let digester = U4TestDigester()

        for (type, bytes) in invalidDocuments {
            #expect(throws: SecretSyncCloudKitError.canonicalSchemaViolation) {
                _ = try SecretSyncCloudKitImmutableRecord(
                    type: type,
                    digest: digester.digest(canonicalBytes: bytes),
                    canonicalBytes: bytes,
                    digester: digester
                )
            }
        }
    }
}
