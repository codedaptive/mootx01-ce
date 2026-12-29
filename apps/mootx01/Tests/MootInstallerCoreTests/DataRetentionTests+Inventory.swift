// DataRetentionTests+Inventory.swift
//
// The filesystem inventory and estate detection.
// Part of the DataRetentionTests suite (described in DataRetentionTests.swift).

import Testing
import Foundation
@testable import MootInstallerCore

extension DataRetentionTests {

    // MARK: - Inventory and detection

    @Test("inventory reports default, named, and mgr; nil when empty")
    func inventoryContents() throws {
        let dir = try makeDataDir("inventory")
        defer { try? FileManager.default.removeItem(at: dir) }
        let defaultDB = dir.appendingPathComponent("databases/default/estate.sqlite")
        let workDB = dir.appendingPathComponent("databases/work/estate.sqlite")
        #expect(DataRetention.dataInventory(
            defaultDatabaseURL: defaultDB, namedDatabaseURLs: [workDB],
            configurationDirectory: dir.appendingPathComponent("missing")) == nil)
        #expect(DataRetention.dataInventory(
            defaultDatabaseURL: defaultDB, namedDatabaseURLs: [workDB], configurationDirectory: dir) == nil)

        let fm = FileManager.default
        try fm.createDirectory(at: defaultDB.deletingLastPathComponent(), withIntermediateDirectories: true)
        fm.createFile(atPath: defaultDB.path, contents: Data("x".utf8))
        try fm.createDirectory(at: workDB.deletingLastPathComponent(), withIntermediateDirectories: true)
        fm.createFile(atPath: workDB.path, contents: Data("x".utf8))
        // A registered estate whose database was never created does not count.
        let emptyDB = dir.appendingPathComponent("databases/empty/estate.sqlite")
        try fm.createDirectory(
            at: dir.appendingPathComponent("moot-mgr"), withIntermediateDirectories: true)
        fm.createFile(
            atPath: dir.appendingPathComponent("moot-mgr/stats.sqlite").path, contents: Data("x".utf8))

        let inv = try #require(DataRetention.dataInventory(
            defaultDatabaseURL: defaultDB, namedDatabaseURLs: [workDB, emptyDB], configurationDirectory: dir))
        #expect(inv.contains("default estate database"))
        #expect(inv.contains("1 named estate(s)"))
        #expect(inv.contains("moot-mgr history database"))
    }

    @Test("estate detection is the record's database file")
    func estateDetection() throws {
        let dir = try makeDataDir("detect")
        defer { try? FileManager.default.removeItem(at: dir) }
        let db = dir.appendingPathComponent("databases/default/estate.sqlite")
        #expect(!DataRetention.estateExists(databaseURL: db))
        let fm = FileManager.default
        try fm.createDirectory(at: db.deletingLastPathComponent(), withIntermediateDirectories: true)
        fm.createFile(atPath: db.path, contents: Data("x".utf8))
        #expect(DataRetention.estateExists(databaseURL: db))
    }
}
