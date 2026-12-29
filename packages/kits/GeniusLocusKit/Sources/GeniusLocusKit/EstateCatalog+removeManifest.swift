// EstateCatalog+removeManifest.swift
//
// Deleting the `estate.json` of an estate whose database is absent.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    /// Delete `estate.json` of the inspected registered SQLite estate whose
    /// database file is absent. Writes nothing and touches no other file. These
    /// validation refusals precede removal and do not modify the directory:
    /// - `unknownName` when no registered record carries `expected.name`; a
    ///   transient record of the same name does not count, even if expected.
    /// - `recordMismatch` when `expected` is transient or its normalised
    ///   directory path or full backend differs from the registered record.
    ///   This check precedes all filesystem inspection and absence success.
    /// - `notSQLiteEstate` when the matching estate is not on SQLite.
    /// - `databaseFilePresent` when anything is at the database path.
    /// - `unreadableEstateManifest` when `verifyFilesStayInside` refuses the
    ///   estate (a symbolic-linked directory or owned file), when the manifest
    ///   path holds something other than a regular file, or when the lstat of
    ///   the database or manifest path fails for a reason other than "no such
    ///   file".
    ///
    /// Directory paths are normalised by `lexicalDirectoryPath`, without
    /// filesystem lookup (a `..` directly under `/` names `/`), then compared by
    /// UTF-8 bytes, as are PostgreSQL connection strings. A `recordMismatch`
    /// carries the two records' directory URLs as stored; the normalised paths
    /// are only compared. Selector
    /// aliases, symbolic links, case folding and Unicode canonical equivalence
    /// must not widen the match beyond the record the caller inspected. This
    /// checks the receiver's snapshot; it does not reload the catalog or
    /// atomically bind catalog lookup to unlink.
    /// For a matching record, no manifest or no estate directory is success and
    /// creates nothing. A failed removal is `unwritableCatalog` naming the manifest.
    public func removeManifest(of expected: EstateRecord) throws {
        let record = try registeredSQLiteRecord(matching: expected)
        // lstat describes the path itself without following a link, so a
        // dangling link counts as present; fileExists(atPath:) follows links and
        // would read it as absent. Only the database file is checked; its
        // sidecars and the queue, vectors and lease files are not.
        switch Self.lstatState(of: record.databaseURL) {
        case .present:
            throw EstateCatalogError.databaseFilePresent(url: record.databaseURL)
        case .unknown(let reason):
            throw EstateCatalogError.unreadableEstateManifest(
                url: record.manifestURL,
                detail: "cannot tell whether \(record.databaseURL.path) exists: \(reason); nothing removed")
        case .absent:
            break
        }
        try Self.unlinkVerifiedManifest(of: record)
    }
}
