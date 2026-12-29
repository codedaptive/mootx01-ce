// EstateCatalogTests+Selector.swift
// EstateCatalogTests: the owned-file spelling, the selector, the db value and registered-record selection (suite declared in EstateCatalogTests.swift).

import Foundation
import MootProductIdentity
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit

extension EstateCatalogTests {
    @Test func recordSpellsEveryOwnedFile() {
        let dir = URL(fileURLWithPath: "/tmp/x/databases/default", isDirectory: true)
        let record = EstateRecord(name: "default", directory: dir)
        #expect(record.ownedFileURLs.map(\.lastPathComponent) == [
            "estate.json", "estate.pid",
            "estate.sqlite", "estate.sqlite-wal", "estate.sqlite-shm",
            "estate.queue.sqlite", "estate.queue.sqlite-wal", "estate.queue.sqlite-shm",
            "estate.vectors.vec", "encode.drain.lease",
        ])
        #expect(record.legacyEncryptionOptOutURL.lastPathComponent == "no-encrypt")
        #expect(EstateCatalogNames.catalogFile == "estatecatalog.json")
        #expect(EstateCatalogNames.databasesFolder == "databases")
        #expect(EstateCatalogNames.defaultEstate == "default")
        #expect(record.ownedFileURLs.allSatisfy { $0.deletingLastPathComponent() == dir.standardizedFileURL })
    }

    @Test func selectorSplitsValueIntoPathAndName() throws {
        let bare = try EstateCatalog.EstateSelector("research")
        #expect(bare.name == "research" && bare.path == nil && bare.directory == nil)
        let abs = try EstateCatalog.EstateSelector("/Volumes/big/research")
        #expect(abs.name == "research")
        #expect(abs.path == URL(fileURLWithPath: "/Volumes/big", isDirectory: true))
        #expect(abs.directory == URL(fileURLWithPath: "/Volumes/big/research", isDirectory: true))
        let combining = try EstateCatalog.EstateSelector("/Volumes/big/\u{0301}x")
        #expect(combining.name == "\u{0301}x")
        #expect(combining.path == URL(fileURLWithPath: "/Volumes/big", isDirectory: true))
        let prepended = try EstateCatalog.EstateSelector("/Volumes/big/\u{0600}/")
        #expect(prepended.name == "\u{0600}")
        #expect(prepended.path == URL(fileURLWithPath: "/Volumes/big", isDirectory: true))
        let rel = try EstateCatalog.EstateSelector("sets/estate_set1/u7")
        let cwd = URL(fileURLWithPath: FileManager.default.currentDirectoryPath, isDirectory: true)
        #expect(rel.directory == cwd.appendingPathComponent("sets/estate_set1/u7", isDirectory: true).standardizedFileURL)
        let trailing = try EstateCatalog.EstateSelector("/Volumes/big/research/")
        #expect(trailing == abs)
        let home = try EstateCatalog.EstateSelector("~/moot/x")
        #expect(home.directory == URL(fileURLWithPath: NSHomeDirectory(), isDirectory: true)
            .appendingPathComponent("moot/x", isDirectory: true).standardizedFileURL)
        let markedHome = try EstateCatalog.EstateSelector("~/\u{0301}lab")
        #expect(markedHome.name == "\u{0301}lab")
        #expect(markedHome.path == URL(fileURLWithPath: NSHomeDirectory(), isDirectory: true).standardizedFileURL)
        // `~user` is a literal component in both ports (the Rust port follows
        // Linux conventions and has no user-database lookup), so it is a
        // directory named `~bob` under the working directory, never a home.
        let user = try EstateCatalog.EstateSelector("~bob/x")
        #expect(user.path == cwd.appendingPathComponent("~bob", isDirectory: true).standardizedFileURL)
        #expect(user.name == "x")
        for bad in ["", "/", "a/..", "./."] {
            #expect(throws: EstateCatalogError.invalidName(bad)) { _ = try EstateCatalog.EstateSelector(bad) }
        }
    }

    @Test func dbValueSelectsRegisteredOrAttachesTransient() throws {
        try withConfiguration { data in
            var catalog = try EstateCatalog.create()
            try catalog.register(name: "research", directory: URL(fileURLWithPath: "/Volumes/big/research", isDirectory: true))

            // Registered name: selected, made active, kind registered.
            let byName = try EstateCatalog.open(selecting: "research")
            #expect(byName.active.name == "research" && byName.active.kind == .registered)
            #expect(byName.records.map(\.name) == ["research", "default"])

            // Unregistered with a path: transient attach at path/name, active, not saved.
            let attached = try EstateCatalog.open(selecting: "/Volumes/tmp/scratch7")
            #expect(attached.active == EstateRecord(name: "scratch7",
                                                    directory: URL(fileURLWithPath: "/Volumes/tmp/scratch7", isDirectory: true),
                                                    kind: .transient))
            #expect(attached.records.count == 3)
            #expect(try EstateCatalog.load().records.count == 2)

            // A mutation while a transient is active still never writes it.
            var live = attached
            try live.register(name: "another", directory: data.appendingPathComponent("databases/another"))
            #expect(try EstateCatalog.load().records.map(\.name) == ["default", "research", "another"])

            // Unregistered without a path: format error.
            #expect(throws: EstateCatalogError.unregisteredWithoutPath("nowhere")) {
                _ = try EstateCatalog.open(selecting: "nowhere")
            }
            // A path no record owns is transient even when its name is registered elsewhere.
            let explicit = try EstateCatalog.open(selecting: "/elsewhere/research")
            #expect(explicit.active.kind == .transient)
            #expect(explicit.active.directory == URL(fileURLWithPath: "/elsewhere/research", isDirectory: true))
            // The registered record's own directory selects that record, as its name does.
            let byDirectory = try EstateCatalog.open(selecting: "/Volumes/big/research")
            #expect(byDirectory.active == byName.active)
            #expect(byDirectory.records.map(\.name) == ["research", "default", "another"])
            // The selector argument re-selects the same record in a child process.
            #expect(byName.active.selectorArgument == "research")
            #expect(attached.active.selectorArgument == "/Volumes/tmp/scratch7")
            #expect(try EstateCatalog.open(selecting: attached.active.selectorArgument).active == attached.active)
        }
    }

    /// S-139 item 1 (K-693): a registered encrypted estate whose database file
    /// is absent, named by its directory, selects its REGISTERED record, so the
    /// open takes the registered posture rather than the transient one (which
    /// would create a plaintext file in the registered estate). The plain path,
    /// a `..` form and a path through a linked volume all resolve by canonical
    /// path. The selection adds no record and writes nothing.
    @Test func registeredDirectoryWithAbsentDatabaseSelectsTheRegisteredRecord() throws {
        try withConfiguration { data in
            let (record, directory) = try registeredEncryptedEstate(in: data, database: nil)
            let catalogBefore = try Data(contentsOf: EstateCatalog.catalogURL)
            let link = data.appendingPathComponent("linked-volume")
            try FileManager.default.createSymbolicLink(
                at: link, withDestinationURL: directory.deletingLastPathComponent())
            for value in [directory.path,
                          directory.deletingLastPathComponent().path + "/other/../research",
                          link.path + "/research"] {
                let selected = try EstateCatalog.open(selecting: value)
                #expect(selected.active == record, "\(value): \(selected.active)")
                #expect(selected.active.kind == .registered)
                #expect(selected.records.map(\.name) == ["research", "default"], "\(value)")
                #expect(selected.active.selectorArgument == "research")
            }
            #expect(!FileManager.default.fileExists(atPath: record.databaseURL.path))
            #expect(try Data(contentsOf: EstateCatalog.catalogURL) == catalogBefore)
        }
    }

    /// A registered estate whose file carries no plaintext SQLite header
    /// (ciphertext bytes) is selected as its registered record by directory.
    @Test func registeredDirectoryWithoutPlaintextHeaderSelectsTheRegisteredRecord() throws {
        try withConfiguration { data in
            let ciphertext = Data((0..<4096).map { UInt8(truncatingIfNeeded: $0 &* 131 &+ 7) })
            let (record, directory) = try registeredEncryptedEstate(in: data, database: ciphertext)
            let selected = try EstateCatalog.open(selecting: directory.path)
            #expect(selected.active == record)
            #expect(selected.active.kind == .registered)
            #expect(selected.records.count == 2)
            #expect(try Data(contentsOf: record.databaseURL) == ciphertext)
        }
    }

    /// A registered estate named by its directory (through a symbolic link or
    /// not) is found as its record; a genuine transient path and a bare
    /// unregistered name are not. `open(selecting:)` asks this question before
    /// any transient attach and attaches only where it answers nil.
    @Test func registeredRecordResolvesByCanonicalDirectory() throws {
        try withConfiguration { data in
            let real = data.appendingPathComponent("volumes/big", isDirectory: true)
            try FileManager.default.createDirectory(at: real.appendingPathComponent("research"), withIntermediateDirectories: true)
            var catalog = try EstateCatalog.create()
            try catalog.register(name: "research", directory: real.appendingPathComponent("research", isDirectory: true))
            // By name.
            #expect(try catalog.registeredRecord(selecting: "research")?.name == "research")
            #expect(try catalog.registeredRecord(selecting: "nowhere") == nil)
            // By directory, plain and with a `..` in the value.
            #expect(try catalog.registeredRecord(selecting: real.path + "/research")?.name == "research")
            #expect(try catalog.registeredRecord(selecting: real.path + "/other/../research")?.name == "research")
            // Through a symbolic link to the volume.
            let link = data.appendingPathComponent("linked-volume")
            try FileManager.default.createSymbolicLink(at: link, withDestinationURL: real)
            #expect(try catalog.registeredRecord(selecting: link.path + "/research")?.name == "research")
            #expect(catalog.record(atDirectory: link.appendingPathComponent("research", isDirectory: true))?.name == "research")
            // An unregistered directory, and a registered directory's sibling: nil.
            #expect(try catalog.registeredRecord(selecting: real.path + "/scratch") == nil)
            #expect(catalog.record(atDirectory: real.appendingPathComponent("research2", isDirectory: true)) == nil)
            // A transient record in the array is never matched by directory.
            let attached = try EstateCatalog.open(selecting: real.path + "/scratch")
            #expect(attached.active.kind == .transient)
            #expect(attached.record(atDirectory: real.appendingPathComponent("scratch", isDirectory: true)) == nil)
            // A malformed value is a selector error, not nil.
            #expect(throws: EstateCatalogError.invalidName("a/..")) { _ = try catalog.registeredRecord(selecting: "a/..") }
        }
    }
}
