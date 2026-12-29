// DbUnregisterCommand.swift
//
// `mootx01 db unregister <name>`: forget a registered estate; its files are untouched.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootEstateOpen

// MARK: - db unregister <name>

struct DbUnregisterCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "unregister",
        abstract: "Forget a registered estate. Its files are not touched; `--db <dir>/<name>` still attaches it."
    )

    @Argument(help: "Registered estate name.")
    var name: String

    func run() async throws {
        var catalog = try EstateOpen.catalog(selecting: nil)
        guard let record = catalog.record(named: name) else {
            throw DbRefusal("no estate named '\(name)' is registered. Run `mootx01 db list`.")
        }
        try catalog.remove(name: name)
        print("Unregistered estate '\(name)'; its files remain at \(record.directory.path).")
    }
}
