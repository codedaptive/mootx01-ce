import Foundation

struct RecoveryCanonicalFields {
    private let values: [UInt16: Data]

    init(
        _ bytes: Data,
        domain: SecretSyncCanonicalDomain,
        required: [UInt16]
    ) throws {
        let document = try SecretSyncCanonicalEncoding.decode(
            bytes,
            expectedDomain: domain
        )
        let values = Dictionary(
            uniqueKeysWithValues: document.fields.map { ($0.tag, $0.value) }
        )
        guard Set(values.keys) == Set(required) else {
            throw FullLossRecoveryContractError.invalidCanonicalShape
        }
        self.values = values
    }

    func data(_ tag: UInt16) throws -> Data {
        guard let value = values[tag] else {
            throw FullLossRecoveryContractError.invalidCanonicalShape
        }
        return value
    }

    func uuid(_ tag: UInt16) throws -> UUID { try Self.uuid(data(tag)) }
    func string(_ tag: UInt16) throws -> String { try Self.string(data(tag)) }
    func uint64(_ tag: UInt16) throws -> UInt64 { try Self.uint64(data(tag)) }
    func digest(_ tag: UInt16) throws -> SecretRecordDigest {
        try SecretRecordDigest(bytes: data(tag))
    }
    func digestSequence(_ tag: UInt16) throws -> [SecretRecordDigest] {
        try Self.sequence(data(tag)).map(SecretRecordDigest.init(bytes:))
    }

    static func uuid(_ data: Data) throws -> UUID {
        guard
            data.count == 36,
            let text = String(data: data, encoding: .utf8),
            text == text.lowercased(),
            let value = UUID(uuidString: text)
        else {
            throw FullLossRecoveryContractError.invalidCanonicalShape
        }
        return value
    }

    static func string(_ data: Data) throws -> String {
        guard let value = String(data: data, encoding: .utf8), !value.isEmpty else {
            throw FullLossRecoveryContractError.invalidCanonicalShape
        }
        return value
    }

    static func uint16(_ data: Data) throws -> UInt16 {
        guard data.count == 2 else {
            throw FullLossRecoveryContractError.invalidCanonicalShape
        }
        return data.reduce(UInt16.zero) { ($0 << 8) | UInt16($1) }
    }

    static func uint64(_ data: Data) throws -> UInt64 {
        guard data.count == 8 else {
            throw FullLossRecoveryContractError.invalidCanonicalShape
        }
        return data.reduce(UInt64.zero) { ($0 << 8) | UInt64($1) }
    }

    static func sequence(_ data: Data) throws -> [Data] {
        let bytes = [UInt8](data)
        guard bytes.count >= 2 else {
            throw FullLossRecoveryContractError.invalidCanonicalShape
        }
        let count = Int(bytes[0]) << 8 | Int(bytes[1])
        var cursor = 2
        var result: [Data] = []
        result.reserveCapacity(count)
        for _ in 0..<count {
            guard cursor + 4 <= bytes.count else {
                throw FullLossRecoveryContractError.invalidCanonicalShape
            }
            let length = Int(bytes[cursor]) << 24
                | Int(bytes[cursor + 1]) << 16
                | Int(bytes[cursor + 2]) << 8
                | Int(bytes[cursor + 3])
            cursor += 4
            guard cursor + length <= bytes.count else {
                throw FullLossRecoveryContractError.invalidCanonicalShape
            }
            result.append(Data(bytes[cursor..<(cursor + length)]))
            cursor += length
        }
        guard cursor == bytes.count else {
            throw FullLossRecoveryContractError.invalidCanonicalShape
        }
        return result
    }

    static func signingDescriptor(
        _ data: Data
    ) throws -> SigningPublicKeyDescriptor {
        let values = try sequence(data)
        guard values.count == 3 else {
            throw FullLossRecoveryContractError.invalidCanonicalShape
        }
        return try SigningPublicKeyDescriptor(
            algorithmIdentifier: string(values[0]),
            keyIdentifier: values[1],
            publicKeyBytes: values[2]
        )
    }

    static func agreementDescriptor(
        _ data: Data
    ) throws -> KeyAgreementPublicKeyDescriptor {
        let values = try sequence(data)
        guard values.count == 3 else {
            throw FullLossRecoveryContractError.invalidCanonicalShape
        }
        return try KeyAgreementPublicKeyDescriptor(
            algorithmIdentifier: string(values[0]),
            keyIdentifier: values[1],
            publicKeyBytes: values[2]
        )
    }
}
