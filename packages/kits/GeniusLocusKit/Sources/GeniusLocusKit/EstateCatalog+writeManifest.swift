// EstateCatalog+writeManifest.swift
//
// Writing an estate's `estate.json`.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    /// Write `estate.json` into the record's directory, atomically, creating
    /// the directory if needed. The one file the catalog writes inside an
    /// estate; it is the manifest, not estate content.
    public static func writeManifest(_ configuration: EstateManifest,
                                          to record: EstateRecord) throws {
        let url = record.manifestURL
        guard configuration.name == record.name else {
            throw EstateCatalogError.unreadableEstateManifest(
                url: url, detail: "configuration names '\(configuration.name)' but the record is '\(record.name)'")
        }
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        do {
            let data = try encoder.encode(configuration)
            try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
            try data.write(to: url, options: .atomic)
        } catch {
            throw EstateCatalogError.unwritableCatalog(url: url, detail: error.localizedDescription)
        }
    }
}
