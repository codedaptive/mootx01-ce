package func refuseProtectedGroupColumn(table: String, column: String, config: EstateEncryptionConfig) throws {
    guard config.usesRowCrypto && rowCryptoProtectedColumns(for: table).contains(column) else { return }
    throw StorageError.invalidQuery(detail: "countGrouped: \(table).\(column) is encrypted and cannot be grouped")
}
