// DrainCommand+CloseEstate.swift
//
// DrainCommand.closeEstate: close the estate and name any write-ahead-log sidecar left behind.

#if os(macOS)
import Foundation
import ArgumentParser
import AriaMCP
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import MootInstallerCore
import MootEstateOpen
import MootProductIdentity
import FactExtractionKit
import MootFactExtractorActivation
import Darwin

extension DrainCommand {
    /// Close the estate: `GeniusLocusKit.close` stops the encode drain worker
    /// (releasing its lease and the queue database) and closes the estate
    /// storage, and SQLite checkpoints a write-ahead log into its database
    /// and removes the `-wal` / `-shm` sidecars when the last connection to
    /// it closes. A sidecar still present afterwards means another process
    /// (a resident serve) holds that database open; it is named on stderr,
    /// because a stash refuses a directory that still carries one.
    static func closeEstate(kit: GeniusLocusKit, handle: EstateHandle, estate: EstateRecord) async {
        do {
            try await kit.close(handle)
        } catch {
            Logging.stderr.log("mootx01 drain warning: estate close failed: \(error)")
        }
        let left = walSidecars(in: estate.directory)
        if !left.isEmpty {
            Logging.stderr.log("mootx01 drain warning: \(left.joined(separator: " ")) still present after close — another process holds the estate open")
        }
    }
}

#endif
