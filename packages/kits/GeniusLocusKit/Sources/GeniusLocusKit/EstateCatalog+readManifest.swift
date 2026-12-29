// EstateCatalog+readManifest.swift
//
// Reading an estate's `estate.json`.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    /// Read `estate.json` from the record's directory. Refuses a file whose
    /// name does not match the record: a directory renamed by hand is not
    /// silently adopted under a new name.
    public static func readManifest(of record: EstateRecord) throws -> EstateManifest {
        let url = record.manifestURL
        let data: Data
        do {
            data = try Data(contentsOf: url)
        } catch {
            throw EstateCatalogError.unreadableEstateManifest(url: url, detail: error.localizedDescription)
        }
        // Strict shape: every top-level key must be one this version knows.
        // JSONDecoder ignores unknown keys, so they are checked here first. A
        // path, a redirect or any unknown field could hide a rogue database
        // under a manifest that looks right.
        let keys: Set<String>
        do {
            guard let object = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
                throw EstateCatalogError.unreadableEstateManifest(url: url, detail: "not a JSON object")
            }
            keys = Set(object.keys)
        } catch let error as EstateCatalogError {
            throw error
        } catch {
            throw EstateCatalogError.unreadableEstateManifest(url: url, detail: error.localizedDescription)
        }
        let unknown = keys.subtracting(EstateManifest.allowedKeys).sorted()
        guard unknown.isEmpty else {
            throw EstateCatalogError.unreadableEstateManifest(
                url: url, detail: "unknown keys \(unknown); a manifest may not carry paths or redirects")
        }
        let manifest: EstateManifest
        do {
            manifest = try JSONDecoder().decode(EstateManifest.self, from: data)
        } catch {
            throw EstateCatalogError.unreadableEstateManifest(url: url, detail: error.localizedDescription)
        }
        guard manifest.fileVersion == EstateManifest.currentFileVersion else {
            throw EstateCatalogError.unreadableEstateManifest(
                url: url, detail: "unsupported estate.json version \(manifest.fileVersion)")
        }
        guard manifest.name == record.name else {
            throw EstateCatalogError.unreadableEstateManifest(
                url: url, detail: "names estate '\(manifest.name)' but the directory is '\(record.name)'")
        }
        try verifyFilesStayInside(record)
        return manifest
    }
}
