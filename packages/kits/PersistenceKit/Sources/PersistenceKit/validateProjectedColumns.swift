// validateProjectedColumns.swift
//
// The declaration check of a projected read (PERSISTENCEKIT_SPEC I-3b, S-190), run after
// the identifier check `validateSQLIdentifier`.

/// Check the column names of a projected read against the table's declaration
/// (PERSISTENCEKIT_SPEC I-3b, S-190).
///
/// The checks run in this order:
/// 1. An empty `columns` list is a full read (S-171): it returns with no check.
/// 2. `table` must pass `validateSQLIdentifier`, else `invalidIdentifier(name: table)`.
/// 3. Every name in `columns` must pass `validateSQLIdentifier`, checked in
///    caller order. The first failure throws `invalidIdentifier` with that name.
///    All identifier checks run before any declaration check.
/// 4. A nil `declared` set means the table has no declaration. The check
///    returns with no error; the undeclared-table behaviour stays as each
///    backend has it.
/// 5. The first name in `columns`, in caller order, that is not in `declared`
///    throws `undeclaredColumn(table:column:)`.
///
/// `declared` holds the declaration's column names and its generated column
/// names, and nothing else. The declaration machinery adds no implicit columns.
/// A store's own additions, such as the protected key identifier `keyID`, are
/// not in `columns` and are never checked.
///
/// - Parameters:
///   - table: The table the read names.
///   - columns: The caller's projection, in caller order.
///   - declared: The declared column names of `table`, or nil when it has no declaration.
/// - Throws: `StorageError.invalidIdentifier` for a malformed table or column
///   name, or `StorageError.undeclaredColumn` for the first undeclared column.
public func validateProjectedColumns(table: String, columns: [String], declared: Set<String>?) throws {
    guard !columns.isEmpty else { return }
    try validateSQLIdentifier(table)
    for column in columns {
        try validateSQLIdentifier(column)
    }
    guard let declared else { return }
    for column in columns where !declared.contains(column) {
        throw StorageError.undeclaredColumn(table: table, column: column)
    }
}
