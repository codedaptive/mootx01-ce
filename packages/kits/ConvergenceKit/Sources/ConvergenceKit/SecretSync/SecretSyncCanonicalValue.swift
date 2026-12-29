import Foundation

enum SecretSyncCanonicalValue {
    static func uuid(_ value: UUID) -> Data {
        Data(value.uuidString.lowercased().utf8)
    }

    static func uint16(_ value: UInt16) -> Data {
        var data = Data()
        data.appendBigEndian(value)
        return data
    }

    static func uint64(_ value: UInt64) -> Data {
        var data = Data()
        data.appendBigEndian(value)
        return data
    }

    static func string(_ value: String) -> Data {
        Data(value.utf8)
    }

    static func sequence(_ values: [Data]) throws -> Data {
        guard
            values.count
                <= SecretSyncCanonicalEncoding.maximumCollectionElementCount
        else {
            throw SecretSyncContractError.tooManyFields
        }
        var output = Data()
        output.appendBigEndian(UInt16(values.count))
        for value in values {
            guard value.count <= SecretSyncCanonicalEncoding.maximumFieldByteCount else {
                throw SecretSyncContractError.fieldTooLarge
            }
            output.appendBigEndian(UInt32(value.count))
            output.append(value)
        }
        guard output.count <= SecretSyncCanonicalEncoding.maximumFieldByteCount else {
            throw SecretSyncContractError.fieldTooLarge
        }
        return output
    }
}
