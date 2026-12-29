// EstateCatalog+unlinkManifest.swift
//
// Deleting an estate's `estate.json` whatever is at its database path.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation

extension EstateCatalog {

    /// Delete `estate.json` of the inspected registered SQLite estate. The
    /// refusals and their order are `removeManifest`'s, except that nothing here
    /// asks whether a database file is present: the caller has already decided
    /// that the declaration may go. No manifest is success.
    func unlinkManifest(of expected: EstateRecord) throws {
        try Self.unlinkVerifiedManifest(of: registeredSQLiteRecord(matching: expected))
    }
}
