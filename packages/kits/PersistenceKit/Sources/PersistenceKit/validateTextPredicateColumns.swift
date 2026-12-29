package func validateTextPredicateColumns(
    table: String,
    predicate: StoragePredicate?,
    actualName: (ColumnType) -> String = { $0.rawValue },
    columnType: (String) throws -> ColumnType?
) throws {
    guard let predicate else { return }
    switch predicate {
    case .and(let parts), .or(let parts):
        for part in parts {
            try validateTextPredicateColumns(
                table: table, predicate: part, actualName: actualName, columnType: columnType)
        }
    case .not(let inner), .literal(let inner):
        try validateTextPredicateColumns(
            table: table, predicate: inner, actualName: actualName, columnType: columnType)
    case .isText(let column):
        try validateSQLIdentifier(column.name)
        guard let type = try columnType(column.name) else {
            throw StorageError.undeclaredColumn(table: table, column: column.name)
        }
        guard type.isStoredAsText else {
            throw StorageError.typeMismatch(column: column.name, expected: .text, actual: actualName(type))
        }
    case .isTrue, .isFalse, .eq, .neq, .lt, .lte, .gt, .gte, .isNull, .isNotNull, .in, .like,
         .bitmaskAll, .bitmaskAny, .bitmaskNone, .bitwiseEq:
        return
    }
}
