// EstateCatalog+CatalogFile.swift
//
// The shape of `estatecatalog.json` and the save that writes it.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    /// `estatecatalog.json`. Every path is absolute: the default database location
    /// and each estate directory. The configuration directory is never
    /// recorded in the file; it is where the file is. An entry's `backend` is
    /// optional and absent for SQLite, so a file without the field reads as
    /// every estate on SQLite. `mounted` names the registered estates mounted
    /// beside the default, in mount order; it is nil, and so left out of the
    /// file, when empty, so a catalog with no mounts keeps the exact bytes it
    /// had before the field existed and a file without it reads as the
    /// default mounted alone. Keys are written sorted, which is the order the
    /// Rust twin declares its fields in.
    struct CatalogFile: Codable, Equatable {
        static let currentVersion = 1
        struct Entry: Codable, Equatable {
            let name: String
            let path: String
            let backend: EstateBackend?
            init(name: String, path: String, backend: EstateBackend? = nil) {
                self.name = name
                self.path = path
                self.backend = backend
            }
        }
        let version: Int
        let defaultLocation: String
        let estates: [Entry]
        let mounted: [String]?
        init(version: Int, defaultLocation: String, estates: [Entry], mounted: [String]? = nil) {
            self.version = version
            self.defaultLocation = defaultLocation
            self.estates = estates
            self.mounted = mounted
        }
    }

    /// Write the catalog file atomically from the current records.
    func save() throws {
        let url = Self.catalogURL
        // Transient records never reach the file.
        let file = CatalogFile(
            version: CatalogFile.currentVersion,
            defaultLocation: defaultLocation.path,
            estates: records.filter { $0.kind == .registered }.map {
                CatalogFile.Entry(name: $0.name, path: $0.directory.path,
                                  backend: $0.backend == .sqlite ? nil : $0.backend)
            },
            // Nil when empty, so a catalog with no mounts is byte-identical
            // to one written before the field existed.
            mounted: mountedNames.isEmpty ? nil : mountedNames)
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
        do {
            let data = try encoder.encode(file)
            try FileManager.default.createDirectory(at: Self.configurationDirectory, withIntermediateDirectories: true)
            try data.write(to: url, options: .atomic)
        } catch {
            throw EstateCatalogError.unwritableCatalog(url: url, detail: error.localizedDescription)
        }
    }
}
