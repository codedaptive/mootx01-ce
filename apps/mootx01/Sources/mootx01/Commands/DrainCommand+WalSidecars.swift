// DrainCommand+WalSidecars.swift
//
// DrainCommand.walSidecars: the SQLite write-ahead-log sidecars in an estate directory.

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
    /// The SQLite write-ahead-log sidecars (`*-wal`, `*-shm`) directly in
    /// `directory`, sorted by name.
    static func walSidecars(in directory: URL) -> [String] {
        let names = (try? FileManager.default.contentsOfDirectory(atPath: directory.path)) ?? []
        return names.filter { $0.hasSuffix("-wal") || $0.hasSuffix("-shm") }.sorted()
    }
}

#endif
