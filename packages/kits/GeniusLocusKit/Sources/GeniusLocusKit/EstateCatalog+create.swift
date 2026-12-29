// EstateCatalog+create.swift
//
// First-run creation of the catalog file.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import Synchronization

extension EstateCatalog {

    /// First run: create the catalog file recording `<configuration>/databases`
    /// as the default database location and one record, the default estate at
    /// `<default location>/default`. Refuses to overwrite: an existing file is
    /// loaded instead, so calling this twice is harmless.
    public static func create() throws -> EstateCatalog {
        let url = catalogURL
        if FileManager.default.fileExists(atPath: url.path) {
            return try load()
        }
        let catalog = initialCatalog()
        try catalog.save()
        GLKLog.kit.info("estate catalog created at \(url.path, privacy: .public)")
        return catalog
    }

    /// The catalog a first run records, built in memory: default location
    /// `<configuration>/databases` and one registered record, `default` at
    /// `<default location>/default`. `create()` saves it; `openFrozen()`
    /// returns it unsaved.
    static func initialCatalog() -> EstateCatalog {
        let location = initialDefaultLocation
        return EstateCatalog(
            defaultLocation: location,
            records: [EstateRecord(name: defaultName,
                                   directory: location.appendingPathComponent(defaultName, isDirectory: true))])
    }
}
