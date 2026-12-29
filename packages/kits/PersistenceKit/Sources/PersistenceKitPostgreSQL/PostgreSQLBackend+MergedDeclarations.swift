// PostgreSQLBackend+MergedDeclarations.swift
//
// PostgreSQLBackend declaration merge rule.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {

    /// Fold `schema` into the declarations the stores read with. Several kits
    /// share one storage, so a later kit's open must not hide an earlier kit's
    /// tables: `columns(for:)` would return nothing for them and every read
    /// would come back empty. A table or index `schema` declares replaces a
    /// same-named one, so a kit's newer version brings its newer layout;
    /// tables its ladder drops leave the view. The first declaration's kit id
    /// and version stay; the per-kit meta keys carry versions.
    package static func mergedDeclarations(_ current: SchemaDeclaration?, _ schema: SchemaDeclaration) -> SchemaDeclaration {
        guard let current else { return schema }
        var tables = current.tables
        for table in schema.tables {
            if let i = tables.firstIndex(where: { $0.name == table.name }) { tables[i] = table } else { tables.append(table) }
        }
        var indices = current.indices
        for index in schema.indices {
            if let i = indices.firstIndex(where: { $0.name == index.name }) { indices[i] = index } else { indices.append(index) }
        }
        let dropped = Set(schema.migrations.flatMap(\.operations).compactMap { op -> String? in
            if case .dropTable(let name) = op { return name } else { return nil }
        }).subtracting(schema.tables.map(\.name))
        tables.removeAll { dropped.contains($0.name) }
        return SchemaDeclaration(
            kitID: current.kitID, version: current.version, tables: tables,
            indices: indices, migrations: current.migrations
        )
    }
}
