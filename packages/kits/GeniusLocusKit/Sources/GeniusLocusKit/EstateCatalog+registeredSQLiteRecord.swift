// EstateCatalog+registeredSQLiteRecord.swift
//
// Matching an inspected record to the registered SQLite record.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation

extension EstateCatalog {

    /// The registered SQLite record that `expected` describes. Throws
    /// `unknownName`, `recordMismatch` or `notSQLiteEstate`, in that order,
    /// before any filesystem inspection.
    func registeredSQLiteRecord(matching expected: EstateRecord) throws -> EstateRecord {
        let name = expected.name
        guard let index = registeredPosition(named: name) else {
            throw EstateCatalogError.unknownName(name)
        }
        let record = records[index]
        // Synthesised decoding bypasses EstateRecord.init, so both directories
        // are normalised here, by `lexicalDirectoryPath`: no filesystem lookup
        // and no change to Unicode spelling, which file-path standardisation
        // can make.
        let expectedKey = Self.lexicalDirectoryPath(expected.directory.path)
        let actualKey = Self.lexicalDirectoryPath(record.directory.path)
        // Swift String equality accepts canonical equivalents. This boundary
        // requires the inspected bytes, for the directory keys and a PostgreSQL
        // connection string alike.
        let backendMatches = switch (expected.backend, record.backend) {
        case (.sqlite, .sqlite):
            true
        case let (.postgresql(expectedConnection), .postgresql(actualConnection)):
            expectedConnection.utf8.elementsEqual(actualConnection.utf8)
        case (.sqlite, .postgresql), (.postgresql, .sqlite):
            false
        }
        guard expected.kind == .registered,
              expectedKey.utf8.elementsEqual(actualKey.utf8),
              backendMatches else {
            throw EstateCatalogError.recordMismatch(
                name: name,
                expectedDirectory: expected.directory,
                actualDirectory: record.directory)
        }
        // A PostgreSQL estate keeps its data behind a connection string, so no
        // file in its directory shows whether it holds any.
        guard record.backend == .sqlite else { throw EstateCatalogError.notSQLiteEstate(name) }
        return record
    }
}
