// SQLiteBackend+OpenSchema.swift
//
// The backend's schema open and openExisting registration.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    func openExistingSchema(_ schema: SchemaDeclaration, checkingLayout: Bool) throws {
        if checkingLayout { try requireCurrentStorageLayout() }
        try schema.requireFrozenVersion(currentSchemaVersion(kitID: schema.kitID))
        for table in schema.tables {
            let statement = try connection.prepare("PRAGMA table_xinfo(\(SQLQuoting.identifier(table.name)))")
            var columns: [String: String] = [:]
            while try statement.step() {
                if let name = statement.columnText(1) { columns[name] = statement.columnText(2)?.uppercased() ?? "" }
            }
            statement.finalize()
            guard !columns.isEmpty, table.columns.allSatisfy({ column in
                let storedType = columns[column.name]
                return storedType == SQLiteSchema.nativeType(column.type)
                    || (column.type == .json && storedType == "TEXT")
            }) else {
                throw StorageError.constraintViolation(detail: "frozen schema is incomplete: \(table.name)")
            }
        }
        try validateTableDeclarations(from: schema)
        registerTableDeclarations(from: schema, recordTransactionUndo: false)
    }

    package func openSchema(_ schema: SchemaDeclaration) throws {
        try refuseOldStorageLayout()
        let creating = try hasNoTables()
        let stored = creating ? nil : try strictLedgerVersion(kitID: schema.kitID)
        try schema.refuseKitVersionConflict(
            stored: stored, declaredTablePresent: !creating && stored == nil && declaredTablePresent(schema))
        if let stored {
            try schema.requireFrozenVersion(stored)
            try validateTableDeclarations(from: schema)
        } else {
            try validateTableDeclarations(from: schema)
            try inOneStepTransaction {
                if creating { try createCurrentStorageLayout() }
                try createDeclaredTables(schema)
                try recordSchemaVersion(kitID: schema.kitID, version: schema.version)
                try createDeclaredIndices(schema)
            }
        }
        registerTableDeclarations(from: schema, recordTransactionUndo: true)
    }
}
