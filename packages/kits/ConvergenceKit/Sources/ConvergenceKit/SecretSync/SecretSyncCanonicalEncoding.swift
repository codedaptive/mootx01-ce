import Foundation

/// Deterministic framing for every SecretSync signed or digested input.
///
/// Frame layout, all big-endian:
/// `magic[4] | version:u16 | domainLength:u16 | domain | fieldCount:u16 |
/// repeated(tag:u16 | length:u32 | value)`.
///
/// Tags are encoded in ascending order. An absent tag and a present zero-byte
/// value are distinct, preserving nil-versus-empty semantics.
public enum SecretSyncCanonicalEncoding {
    public static let schemaVersion: UInt16 = 1
    public static let maximumDomainByteCount = 64
    public static let maximumFieldCount = 64
    public static let maximumCollectionElementCount = Int(UInt16.max)
    public static let maximumFieldByteCount = 1_048_576
    public static let maximumMessageByteCount = 4_194_304

    private static let magic = Data([0x53, 0x53, 0x43, 0x50]) // "SSCP"

    public static func encode(
        domain: SecretSyncCanonicalDomain,
        fields: [SecretSyncCanonicalField]
    ) throws -> Data {
        guard fields.count <= maximumFieldCount else {
            throw SecretSyncContractError.tooManyFields
        }

        let domainBytes = Data(domain.rawValue.utf8)
        guard !domainBytes.isEmpty, domainBytes.count <= maximumDomainByteCount else {
            throw SecretSyncContractError.invalidCanonicalDomain
        }

        let sortedFields = fields.sorted { $0.tag < $1.tag }
        var previousTag: UInt16?
        for field in sortedFields {
            guard field.tag != 0 else {
                throw SecretSyncContractError.invalidFieldTag
            }
            if previousTag == field.tag {
                throw SecretSyncContractError.duplicateField(tag: field.tag)
            }
            guard field.value.count <= maximumFieldByteCount else {
                throw SecretSyncContractError.fieldTooLarge
            }
            previousTag = field.tag
        }

        var output = Data()
        output.append(magic)
        output.appendBigEndian(schemaVersion)
        output.appendBigEndian(UInt16(domainBytes.count))
        output.append(domainBytes)
        output.appendBigEndian(UInt16(sortedFields.count))

        for field in sortedFields {
            output.appendBigEndian(field.tag)
            output.appendBigEndian(UInt32(field.value.count))
            output.append(field.value)
            guard output.count <= maximumMessageByteCount else {
                throw SecretSyncContractError.messageTooLarge
            }
        }
        return output
    }

    public static func decode(
        _ bytes: Data,
        expectedDomain: SecretSyncCanonicalDomain
    ) throws -> SecretSyncCanonicalDocument {
        guard bytes.count <= maximumMessageByteCount else {
            throw SecretSyncContractError.messageTooLarge
        }

        var cursor = CanonicalCursor(bytes)
        guard try cursor.read(count: magic.count) == magic else {
            throw SecretSyncContractError.invalidCanonicalMagic
        }

        let version = try cursor.readUInt16()
        guard version == schemaVersion else {
            throw SecretSyncContractError.unsupportedSchemaVersion(version)
        }

        let domainLength = Int(try cursor.readUInt16())
        guard domainLength > 0, domainLength <= maximumDomainByteCount else {
            throw SecretSyncContractError.invalidCanonicalDomain
        }
        let domainBytes = try cursor.read(count: domainLength)
        guard
            let domainText = String(data: domainBytes, encoding: .utf8),
            let domain = SecretSyncCanonicalDomain(rawValue: domainText)
        else {
            throw SecretSyncContractError.invalidCanonicalDomain
        }
        guard domain == expectedDomain else {
            throw SecretSyncContractError.domainMismatch
        }

        let fieldCount = Int(try cursor.readUInt16())
        guard fieldCount <= maximumFieldCount else {
            throw SecretSyncContractError.tooManyFields
        }

        var fields: [SecretSyncCanonicalField] = []
        fields.reserveCapacity(fieldCount)
        var previousTag: UInt16?
        for _ in 0..<fieldCount {
            let tag = try cursor.readUInt16()
            guard tag != 0 else {
                throw SecretSyncContractError.invalidFieldTag
            }
            if let previousTag {
                guard tag > previousTag else {
                    if tag == previousTag {
                        throw SecretSyncContractError.duplicateField(tag: tag)
                    }
                    throw SecretSyncContractError.nonCanonicalFieldOrder
                }
            }

            let length = Int(try cursor.readUInt32())
            guard length <= maximumFieldByteCount else {
                throw SecretSyncContractError.fieldTooLarge
            }
            fields.append(
                SecretSyncCanonicalField(
                    tag: tag,
                    value: try cursor.read(count: length)
                )
            )
            previousTag = tag
        }

        guard cursor.isAtEnd else {
            throw SecretSyncContractError.trailingCanonicalBytes
        }
        return SecretSyncCanonicalDocument(
            schemaVersion: version,
            domain: domain,
            fields: fields
        )
    }
}
