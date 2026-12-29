// foldingTableDeclarations.swift
//
// Folds one committed migration hop into the table layouts used for typed reads.

import Foundation

/// Fold one committed hop into the layouts used for typed reads. Registered
/// tables seed the fold from the registry. After the first hop's table creation,
/// callers seed unregistered tables from the final declaration restricted to
/// physically present columns (including generated columns), before its operations.
/// A newly created table therefore keeps its full layout, while an older on-disk
/// table gains no future-hop columns. Operations with no InMemory layout effect
/// leave these declarations alone.
package func foldingTableDeclarations(
    _ tables: [TableDeclaration],
    operations: [SchemaOperation]
) -> [TableDeclaration] {
    var result = tables
    for operation in operations {
        switch operation {
        case .createTable(let table):
            if let index = result.firstIndex(where: { $0.name == table.name }) {
                result[index] = table
            } else {
                result.append(table)
            }
        case .dropTable(let name):
            result.removeAll { $0.name == name }
        case .addColumn(let name, let column):
            guard let index = result.firstIndex(where: { $0.name == name }),
                  !result[index].columns.contains(where: { $0.name == column.name }) else { continue }
            let table = result[index]
            result[index] = TableDeclaration(
                name: table.name, columns: table.columns + [column],
                primaryKey: table.primaryKey, uniqueConstraints: table.uniqueConstraints,
                generatedColumns: table.generatedColumns, appendOnly: table.appendOnly,
                hashable: table.hashable
            )
        case .dropColumn(let name, let columnName):
            guard let index = result.firstIndex(where: { $0.name == name }) else { continue }
            let table = result[index]
            result[index] = TableDeclaration(
                name: table.name, columns: table.columns.filter { $0.name != columnName },
                primaryKey: table.primaryKey, uniqueConstraints: table.uniqueConstraints,
                generatedColumns: table.generatedColumns, appendOnly: table.appendOnly,
                hashable: table.hashable
            )
        case .renameColumn, .addIndex, .dropIndex, .custom, .rebuildTable:
            break
        }
    }
    return result
}
