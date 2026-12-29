import Foundation

enum SecretSyncContractBounds {
    static let maximumAlgorithmIdentifierBytes = 128
    static let maximumOpaqueValueBytes = 65_536

    static func requireOpaqueBytes(_ value: Data, field: String) throws {
        guard !value.isEmpty else {
            throw SecretSyncContractError.emptyValue(field: field)
        }
        guard value.count <= maximumOpaqueValueBytes else {
            throw SecretSyncContractError.valueTooLarge(field: field)
        }
    }

    static func requireAlgorithmIdentifier(_ value: String) throws {
        let bytes = Data(value.utf8)
        guard !bytes.isEmpty else {
            throw SecretSyncContractError.emptyValue(field: "algorithmIdentifier")
        }
        guard bytes.count <= maximumAlgorithmIdentifierBytes else {
            throw SecretSyncContractError.valueTooLarge(field: "algorithmIdentifier")
        }
    }

    static func sortedUniqueUUIDs(
        _ values: [UUID],
        field: String,
        allowEmpty: Bool = false
    ) throws -> [UUID] {
        if !allowEmpty, values.isEmpty {
            throw SecretSyncContractError.emptySet(field: field)
        }
        let sorted = values.sorted {
            $0.uuidString.lowercased() < $1.uuidString.lowercased()
        }
        for index in sorted.indices.dropFirst() where sorted[index] == sorted[index - 1] {
            throw SecretSyncContractError.duplicateIdentifier(field: field)
        }
        return sorted
    }
}
