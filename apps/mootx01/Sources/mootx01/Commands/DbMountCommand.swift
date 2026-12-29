// DbMountCommand.swift
//
// `mootx01 db mount <name>`: record a registered estate as mounted in the catalog.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootEstateOpen

// MARK: - db mount <name>

/// `db mount <name>`: record a registered estate as mounted in the catalog.
///
/// Only the catalog changes. The estate's files are not opened here; a running
/// resident reads the mounted list at its next start.
struct DbMountCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "mount",
        abstract: "Record a registered estate as mounted. Its files are not touched."
    )

    @Argument(help: "Registered estate name.")
    var name: String

    func run() async throws {
        var catalog = try EstateOpen.catalog(selecting: nil)
        // Same selector test as `db open`: a `<dir>/<name>` value is not a registered name.
        // A value the selector cannot parse ('', '.', '..', a name with a space) is not a
        // registered name either, so it takes the unregistered-name text, as in Rust.
        guard let selector = try? EstateCatalog.EstateSelector(name) else {
            Logging.stderr.log("no estate named '\(name)' is registered. Run `mootx01 db list`.")
            throw ExitCode.failure
        }
        guard selector.path == nil else {
            Logging.stderr.log("`db mount` takes a registered name; register '\(name)' first with `mootx01 db register`.")
            throw ExitCode.failure
        }
        guard let record = catalog.record(named: selector.name) else {
            Logging.stderr.log("no estate named '\(selector.name)' is registered. Run `mootx01 db list`.")
            throw ExitCode.failure
        }
        // The active estate counts as mounted. Already mounted is a no-op: the catalog is not saved.
        if catalog.isMounted(name: selector.name) {
            print("Estate '\(selector.name)' is already mounted.")
            return
        }
        // Same missing-manifest check and wording as `db register` uses for an unmatched selector.
        guard FileManager.default.fileExists(atPath: record.manifestURL.path) else {
            Logging.stderr.log("no estate at \(record.directory.path): its \(EstateCatalogNames.manifest) is missing")
            throw ExitCode.failure
        }
        try catalog.mount(name: selector.name)
        print("Mounted estate '\(selector.name)'. A running resident serves it from its next start.")
    }
}
