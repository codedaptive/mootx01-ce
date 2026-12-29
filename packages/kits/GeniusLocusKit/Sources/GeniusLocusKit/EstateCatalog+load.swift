// EstateCatalog+load.swift
//
// Reading the catalog file.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    public static func load() throws -> EstateCatalog {
        let url = catalogURL
        let data: Data
        do {
            data = try Data(contentsOf: url)
        } catch {
            throw EstateCatalogError.unreadableCatalog(url: url, detail: error.localizedDescription)
        }
        let file: CatalogFile
        do {
            file = try JSONDecoder().decode(CatalogFile.self, from: data)
        } catch {
            throw EstateCatalogError.unreadableCatalog(url: url, detail: error.localizedDescription)
        }
        guard file.version == CatalogFile.currentVersion else {
            throw EstateCatalogError.unreadableCatalog(
                url: url, detail: "unsupported catalog version \(file.version)")
        }
        guard !file.estates.isEmpty else { throw EstateCatalogError.emptyCatalog(url: url) }
        guard file.defaultLocation.unicodeScalars.first == "/" else {
            throw EstateCatalogError.unreadableCatalog(
                url: url, detail: "defaultLocation must be an absolute path")
        }
        let mountedNames = file.mounted ?? []
        for (index, name) in mountedNames.enumerated() {
            guard file.estates.contains(where: { $0.name == name }) else {
                throw EstateCatalogError.unreadableCatalog(
                    url: url, detail: "mounted names '\(name)', which is not a registered estate")
            }
            guard !mountedNames[..<index].contains(name) else {
                throw EstateCatalogError.unreadableCatalog(
                    url: url, detail: "mounted names '\(name)' more than once")
            }
        }
        let records = file.estates.map {
            EstateRecord(name: $0.name, directory: URL(fileURLWithPath: $0.path, isDirectory: true),
                         backend: $0.backend ?? .sqlite)
        }
        return EstateCatalog(defaultLocation: URL(fileURLWithPath: file.defaultLocation, isDirectory: true),
                             records: records, mountedNames: mountedNames)
    }
}
