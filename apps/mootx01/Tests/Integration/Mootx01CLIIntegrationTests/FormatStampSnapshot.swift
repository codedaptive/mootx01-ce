// FormatStampSnapshot.swift
//
// The estate state a refused open is compared against.

#if os(macOS)
import Foundation
import SQLite3
import Testing
@_spi(Testing) import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootEstateOpen
@testable import MootInstallerCore
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

/// What an open is checked against: the database file's bytes, the `-wal` sidecar's
/// bytes, `estate.json`'s bytes when the file exists, and every name in the estate
/// directory.
struct FormatStampSnapshot {
    let database: Data
    let manifest: Data?
    /// The `-wal` sidecar's bytes, nil when the file is absent.
    let wal: Data?
    let names: Set<String>

    init(_ record: EstateRecord) throws {
        database = try Data(contentsOf: record.databaseURL)
        if FileManager.default.fileExists(atPath: record.manifestURL.path) {
            manifest = try Data(contentsOf: record.manifestURL)
        } else {
            manifest = nil
        }
        let walURL = URL(fileURLWithPath: record.databaseURL.path + "-wal")
        if FileManager.default.fileExists(atPath: walURL.path) {
            wal = try Data(contentsOf: walURL)
        } else {
            wal = nil
        }
        names = Set(try FileManager.default.contentsOfDirectory(atPath: record.directory.path))
    }

    /// The names a refused open may add. SQLite creates `-wal` and `-shm` when a
    /// connection opens the file. `queue.sqlite` is written by the queue's own open,
    /// which the stamp check does not cover; this check allows it so the test stays about
    /// the stamp check. A `-wal` that a refusal left behind is checked by the bytes
    /// assertion in `FormatStampExpect.untouched`, not here.
    static func isAllowedNewName(_ name: String) -> Bool {
        name.hasSuffix("-wal") || name.hasSuffix("-shm") || name == EstateCatalogNames.queue
    }
}

#endif
