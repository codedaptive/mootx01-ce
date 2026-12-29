package func validateGroupColumn(table: String, groupBy: GroupKey, declaration: TableDeclaration?) throws {
    let column = groupBy.column
    try validateSQLIdentifier(table)
    try validateSQLIdentifier(column)
    guard let declaration else {
        throw StorageError.undeclaredColumn(table: table, column: column)
    }
    try validateProjectedColumns(table: table, columns: [column], declared: declaration.projectableColumnNames)
    if let declaredType = declaration.columns.first(where: { $0.name == column })?.type
        ?? declaration.generatedColumns.first(where: { $0.name == column })?.type,
       declaredType != .text {
        throw StorageError.typeMismatch(column: column, expected: .text, actual: declaredType.rawValue)
    }
}
