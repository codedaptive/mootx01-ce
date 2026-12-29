import Foundation

func sortedUniqueCategories(
    _ values: [PurgeArtifactCategory],
    field: String
) throws -> [PurgeArtifactCategory] {
    guard !values.isEmpty else {
        throw SecretSyncContractError.emptySet(field: field)
    }
    let sorted = values.sorted { $0.rawValue < $1.rawValue }
    for index in sorted.indices.dropFirst() where sorted[index] == sorted[index - 1] {
        throw SecretSyncContractError.duplicateIdentifier(field: field)
    }
    return sorted
}

func sortedUniqueDigests(
    _ values: [SecretRecordDigest],
    field: String,
    allowEmpty: Bool = false
) throws -> [SecretRecordDigest] {
    if !allowEmpty, values.isEmpty {
        throw SecretSyncContractError.emptySet(field: field)
    }
    let sorted = values.sorted {
        $0.bytes.lexicographicallyPrecedes($1.bytes)
    }
    for index in sorted.indices.dropFirst() where sorted[index] == sorted[index - 1] {
        throw SecretSyncContractError.duplicateIdentifier(field: field)
    }
    return sorted
}

func sortedUniqueRecords<Record>(
    _ values: [Record],
    digest: KeyPath<Record, SecretRecordDigest>,
    field: String,
    allowEmpty: Bool = false
) throws -> [Record] {
    if !allowEmpty, values.isEmpty {
        throw SecretSyncContractError.emptySet(field: field)
    }
    let sorted = values.sorted {
        $0[keyPath: digest].bytes.lexicographicallyPrecedes(
            $1[keyPath: digest].bytes
        )
    }
    for index in sorted.indices.dropFirst()
    where sorted[index][keyPath: digest] == sorted[index - 1][keyPath: digest] {
        throw SecretSyncContractError.duplicateIdentifier(field: field)
    }
    return sorted
}
