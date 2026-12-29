// EstateCatalog+renameSaving.swift
//
// Renaming a registered estate: the estate's manifest name, then the catalog
// file, with the catalog save passed in.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    mutating func rename(_ name: String, to newName: String,
                         saving save: (EstateCatalog) throws -> Void) throws {
        guard Self.isValidName(newName) else { throw EstateCatalogError.invalidName(newName) }
        guard let index = registeredPosition(named: name) else {
            throw EstateCatalogError.unknownName(name)
        }
        guard newName == name || registeredPosition(named: newName) == nil else {
            throw EstateCatalogError.duplicateName(newName)
        }
        var renamed = self
        renamed.records[index] = EstateRecord(name: newName, directory: records[index].directory,
                                              backend: records[index].backend)
        renamed.mountedNames = mountedNames.map { $0 == name ? newName : $0 }
        let oldManifest = try Self.manifestToRename(records[index])
        if let old = oldManifest {
            try Self.writeManifest(
                EstateManifest(name: newName, schemaVersion: old.schemaVersion, formatVersion: old.formatVersion,
                               encryption: old.encryption, created: old.created),
                to: renamed.records[index])
        }
        do {
            try save(renamed)
        } catch {
            if let old = oldManifest { try? Self.writeManifest(old, to: records[index]) }
            throw error
        }
        self = renamed
    }

    private static func manifestToRename(_ record: EstateRecord) throws -> EstateManifest? {
        var info = stat()
        if lstat(record.manifestURL.path, &info) != 0 && errno == ENOENT { return nil }
        return try readManifest(of: record)
    }
}
