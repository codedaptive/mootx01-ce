import Foundation
import Testing
@testable import ConvergenceKit

extension SecretSyncContractTests {
    @Test("canonical fields are sorted and the golden frame is stable")
    func canonicalGoldenFrame() throws {
        let first = SecretSyncCanonicalField(tag: 1, value: Data([0xAA]))
        let second = SecretSyncCanonicalField(tag: 2, value: Data([0xBB]))

        let ascending = try SecretSyncCanonicalEncoding.encode(
            domain: .trustedDeviceCredential,
            fields: [first, second]
        )
        let descending = try SecretSyncCanonicalEncoding.encode(
            domain: .trustedDeviceCredential,
            fields: [second, first]
        )
        #expect(ascending == descending)

        let oneField = try SecretSyncCanonicalEncoding.encode(
            domain: .trustedDeviceCredential,
            fields: [first]
        )
        #expect(
            oneField.hexString
                == "53534350000100257365637265742d73796e632f747275737465642d6465766963652d63726564656e7469616c0001000100000001aa"
        )

        let decoded = try SecretSyncCanonicalEncoding.decode(
            ascending,
            expectedDomain: .trustedDeviceCredential
        )
        #expect(decoded.fields.map(\.tag) == [1, 2])
        #expect(decoded.fields.map(\.value) == [Data([0xAA]), Data([0xBB])])
    }

    @Test("canonical framing rejects ambiguity and malformed input")
    func canonicalFramingFailsClosed() throws {
        let field = SecretSyncCanonicalField(tag: 1, value: Data([0xAA]))
        let valid = try SecretSyncCanonicalEncoding.encode(
            domain: .trustedDeviceCredential,
            fields: [field]
        )

        expectContractError(.duplicateField(tag: 1)) {
            _ = try SecretSyncCanonicalEncoding.encode(
                domain: .trustedDeviceCredential,
                fields: [field, field]
            )
        }
        expectContractError(.domainMismatch) {
            _ = try SecretSyncCanonicalEncoding.decode(valid, expectedDomain: .secretPolicyEpoch)
        }

        var unknownVersion = valid
        unknownVersion[5] = 0x02
        expectContractError(.unsupportedSchemaVersion(2)) {
            _ = try SecretSyncCanonicalEncoding.decode(
                unknownVersion,
                expectedDomain: .trustedDeviceCredential
            )
        }

        expectContractError(.truncatedCanonicalBytes) {
            _ = try SecretSyncCanonicalEncoding.decode(
                Data(valid.dropLast()),
                expectedDomain: .trustedDeviceCredential
            )
        }

        var trailing = valid
        trailing.append(0)
        expectContractError(.trailingCanonicalBytes) {
            _ = try SecretSyncCanonicalEncoding.decode(
                trailing,
                expectedDomain: .trustedDeviceCredential
            )
        }

        expectContractError(.fieldTooLarge) {
            _ = try SecretSyncCanonicalEncoding.encode(
                domain: .trustedDeviceCredential,
                fields: [
                    SecretSyncCanonicalField(
                        tag: 1,
                        value: Data(
                            repeating: 0,
                            count: SecretSyncCanonicalEncoding.maximumFieldByteCount + 1
                        )
                    ),
                ]
            )
        }
    }

    @Test("decode bounds, canonical order, and envelope versions fail closed")
    func adversarialCanonicalAndVersionMatrix() throws {
        let duplicate = rawCanonicalFrame(
            domain: .trustedDeviceCredential,
            fields: [(1, Data([0x01])), (1, Data([0x02]))]
        )
        expectContractError(.duplicateField(tag: 1)) {
            _ = try SecretSyncCanonicalEncoding.decode(
                duplicate,
                expectedDomain: .trustedDeviceCredential
            )
        }
        let outOfOrder = rawCanonicalFrame(
            domain: .trustedDeviceCredential,
            fields: [(2, Data([0x02])), (1, Data([0x01]))]
        )
        expectContractError(.nonCanonicalFieldOrder) {
            _ = try SecretSyncCanonicalEncoding.decode(
                outOfOrder,
                expectedDomain: .trustedDeviceCredential
            )
        }
        let oversizedLength = rawCanonicalFrame(
            domain: .trustedDeviceCredential,
            fields: [(1, Data())],
            declaredLengths: [
                UInt32(SecretSyncCanonicalEncoding.maximumFieldByteCount + 1),
            ]
        )
        expectContractError(.fieldTooLarge) {
            _ = try SecretSyncCanonicalEncoding.decode(
                oversizedLength,
                expectedDomain: .trustedDeviceCredential
            )
        }
        expectContractError(.messageTooLarge) {
            _ = try SecretSyncCanonicalEncoding.decode(
                Data(
                    repeating: 0,
                    count:
                        SecretSyncCanonicalEncoding.maximumMessageByteCount + 1
                ),
                expectedDomain: .trustedDeviceCredential
            )
        }
        expectContractError(.tooManyFields) {
            _ = try SecretSyncCanonicalValue.sequence(
                Array(
                    repeating: Data(),
                    count:
                        SecretSyncCanonicalEncoding
                        .maximumCollectionElementCount + 1
                )
            )
        }
        expectContractError(.unsupportedSchemaVersion(2)) {
            _ = try SealedPayload(
                recordDigest: digest(0x92),
                scopeID: scopeID,
                scopeSnapshotDigest: digest(0x93),
                policyEpoch: 2,
                policyDigest: digest(0x94),
                generationID: generationID,
                formatVersion: 2,
                ciphertextBytes: Data([0x01])
            )
        }
    }
}

private extension Data {
    var hexString: String {
        map { String(format: "%02x", $0) }.joined()
    }
}

private func rawCanonicalFrame(
    domain: SecretSyncCanonicalDomain,
    fields: [(UInt16, Data)],
    declaredLengths: [UInt32]? = nil
) -> Data {
    var output = Data([0x53, 0x53, 0x43, 0x50, 0x00, 0x01])
    let domainBytes = Data(domain.rawValue.utf8)
    output.append(contentsOf: [
        UInt8(truncatingIfNeeded: domainBytes.count >> 8),
        UInt8(truncatingIfNeeded: domainBytes.count),
    ])
    output.append(domainBytes)
    output.append(contentsOf: [
        UInt8(truncatingIfNeeded: fields.count >> 8),
        UInt8(truncatingIfNeeded: fields.count),
    ])
    for (index, field) in fields.enumerated() {
        output.append(contentsOf: [
            UInt8(truncatingIfNeeded: field.0 >> 8),
            UInt8(truncatingIfNeeded: field.0),
        ])
        let length = declaredLengths?[index] ?? UInt32(field.1.count)
        output.append(contentsOf: [
            UInt8(truncatingIfNeeded: length >> 24),
            UInt8(truncatingIfNeeded: length >> 16),
            UInt8(truncatingIfNeeded: length >> 8),
            UInt8(truncatingIfNeeded: length),
        ])
        output.append(field.1)
    }
    return output
}
