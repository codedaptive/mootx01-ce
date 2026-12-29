// DbRegisterCommand.swift
//
// `mootx01 db register <value>`: register an estate that already exists.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootEstateOpen

// MARK: - db register <value>

struct DbRegisterCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "register",
        abstract: "Register an existing estate in the catalog. Refuses any registered name or path. Its files are not touched."
    )

    @Argument(help: "Estate name (at the default location) or <dir>/<name>.")
    var value: String

    func run() async throws {
        var catalog = try EstateOpen.catalog(selecting: nil)
        if let existing = try catalog.registeredRecord(selecting: value) {
            throw DbRefusal("an estate named '\(existing.name)' is already registered")
        }
        let selector = try EstateCatalog.EstateSelector(value)
        let directory = selector.directory ?? catalog.directory(forBareName: selector.name)
        let record = EstateRecord(name: selector.name, directory: directory)
        do {
            try EstateCatalog.refuseInsideInstallTree(record.directory)
        } catch {
            throw DbRefusal(String(describing: error))
        }
        guard FileManager.default.fileExists(atPath: record.manifestURL.path) else {
            throw DbRefusal("no estate at \(record.directory.path): its \(EstateCatalogNames.manifest) is missing")
        }
        _ = try EstateCatalog.readManifest(of: record)   // names this estate, files inside, no redirects
        try catalog.register(name: record.name, directory: record.directory)
        print("Registered estate '\(record.name)' at \(record.directory.path).")
    }
}
