// DbUnmountCommand.swift
//
// `mootx01 db unmount <name>`: remove a registered estate's mount from the catalog.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootEstateOpen

// MARK: - db unmount <name>

/// `db unmount <name>`: remove a registered estate's mount from the catalog.
///
/// The active estate is always mounted and cannot be unmounted; make another
/// estate active first. Only the catalog changes; the estate's files are not touched.
struct DbUnmountCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "unmount",
        abstract: "Remove a registered estate's mount. Its files are not touched."
    )

    @Argument(help: "Registered estate name.")
    var name: String

    func run() async throws {
        var catalog = try EstateOpen.catalog(selecting: nil)
        // Same selector test as `db open`: a `<dir>/<name>` value is not a registered name.
        // A value the selector cannot parse takes the unregistered-name text, as in Rust.
        guard let selector = try? EstateCatalog.EstateSelector(name) else {
            Logging.stderr.log("no estate named '\(name)' is registered. Run `mootx01 db list`.")
            throw ExitCode.failure
        }
        guard selector.path == nil else {
            Logging.stderr.log("`db unmount` takes a registered name: '\(name)'.")
            throw ExitCode.failure
        }
        guard catalog.record(named: selector.name) != nil else {
            Logging.stderr.log("no estate named '\(selector.name)' is registered. Run `mootx01 db list`.")
            throw ExitCode.failure
        }
        // records[0] is the active estate. It is always mounted, so it cannot be unmounted.
        if catalog.records.first?.name == selector.name {
            Logging.stderr.log("'\(selector.name)' is the active estate and is always mounted; make another estate active with `mootx01 db open` first.")
            throw ExitCode.failure
        }
        guard catalog.isMounted(name: selector.name) else {
            print("Estate '\(selector.name)' is not mounted.")
            return
        }
        try catalog.unmount(name: selector.name)
        print("Unmounted estate '\(selector.name)'. A running resident stops serving it at its next start.")
    }
}
