// EstateCatalogTests+Registry.swift
// EstateCatalogTests: frozen opens, loading the catalog and the register, relocate, rename (with its estate.json rewrite), activate and remove operations (suite declared in EstateCatalogTests.swift).

import Foundation
import MootProductIdentity
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit

extension EstateCatalogTests {
    /// A frozen open with no catalog file returns the default catalog in
    /// memory and writes nothing: the configuration directory stays empty,
    /// and one that does not exist is not created. The catalog it returns is
    /// the one `create()` writes.
    @Test func openFrozenOnADirectoryWithNoCatalogWritesNothing() throws {
        try withConfiguration { data in
            let frozen = try EstateCatalog.openFrozen()
            #expect(frozen.records.count == 1)
            #expect(frozen.active.name == EstateCatalog.defaultName)
            #expect(frozen.active.kind == .registered)
            #expect(frozen.defaultLocation == EstateCatalog.initialDefaultLocation)
            #expect(frozen.active.directory == frozen.directory(forBareName: EstateCatalog.defaultName))
            #expect(!FileManager.default.fileExists(atPath: EstateCatalog.catalogURL.path), "the frozen open wrote the catalog file")
            #expect(try listing(data).isEmpty, "the frozen open wrote into the configuration directory")
            #expect(try EstateCatalog.create() == frozen)
        }
        let parent = try scratch()
        defer { try? FileManager.default.removeItem(at: parent) }
        let absent = parent.appendingPathComponent("absent", isDirectory: true)
        try EstateCatalog.$scopedConfigurationDirectory.withValue(absent) {
            let frozen = try EstateCatalog.openFrozen()
            #expect(frozen.active.directory.path == absent.appendingPathComponent("databases/default").path)
            #expect(!FileManager.default.fileExists(atPath: absent.path), "the frozen open created the configuration directory")
        }
    }

    /// A frozen selecting open selects exactly as `open(selecting:)` does and
    /// writes nothing. With no catalog file: a transient path attaches in
    /// memory and nothing appears on disk, and a bare unregistered name is
    /// refused. With a catalog file: a registered name and a registered
    /// record's directory select the registered record (S-139), any other
    /// path attaches a transient, a bare unregistered name is refused, and
    /// the file's bytes and modification date are unchanged.
    @Test func openFrozenSelectingSelectsAsOpenSelectingAndWritesNothing() throws {
        try withConfiguration { data in
            let scratch7 = data.appendingPathComponent("elsewhere/scratch7", isDirectory: true)
            let attached = try EstateCatalog.openFrozen(selecting: scratch7.path)
            #expect(attached.active.name == "scratch7" && attached.active.kind == .transient)
            #expect(attached.active.directory.path == scratch7.path)
            #expect(attached.records.map(\.name) == ["scratch7", "default"])
            #expect(throws: EstateCatalogError.unregisteredWithoutPath("nowhere")) {
                _ = try EstateCatalog.openFrozen(selecting: "nowhere")
            }
            #expect(try listing(data).isEmpty, "the frozen selecting open wrote into the configuration directory")

            let research = data.appendingPathComponent("volumes/research", isDirectory: true)
            var catalog = try EstateCatalog.create()
            try catalog.register(name: "research", directory: research)
            let url = EstateCatalog.catalogURL
            let bytes = try Data(contentsOf: url)
            let modified = try FileManager.default.attributesOfItem(atPath: url.path)[.modificationDate] as? Date
            let before = try listing(data)

            #expect(try EstateCatalog.openFrozen() == EstateCatalog.load())
            for value in ["research", research.path] {
                let selected = try EstateCatalog.openFrozen(selecting: value)
                #expect(selected.active.name == "research" && selected.active.kind == .registered)
                #expect(try selected == EstateCatalog.open(selecting: value))
            }
            let transient = try EstateCatalog.openFrozen(selecting: scratch7.path)
            #expect(transient.active.kind == .transient)
            #expect(transient.records.map(\.name) == ["scratch7", "default", "research"])
            #expect(throws: EstateCatalogError.unregisteredWithoutPath("nowhere")) {
                _ = try EstateCatalog.openFrozen(selecting: "nowhere")
            }

            #expect(try Data(contentsOf: url) == bytes, "the catalog file's bytes changed")
            #expect(try FileManager.default.attributesOfItem(atPath: url.path)[.modificationDate] as? Date == modified,
                    "the catalog file was rewritten")
            #expect(try listing(data) == before)
        }
    }

    @Test func loadReadsTheDefaultLocationAndAbsolutePaths() throws {
        try withConfiguration { data in
            let external = try scratch()
            defer { try? FileManager.default.removeItem(at: external) }
            let json = """
            {"version": 1, "defaultLocation": "/Volumes/moot/databases", "estates": [
              {"name": "research", "path": "\(external.path)"},
              {"name": "default", "path": "/Volumes/moot/databases/default"}
            ]}
            """
            try json.write(to: EstateCatalog.catalogURL, atomically: true, encoding: .utf8)
            let catalog = try EstateCatalog.load()
            #expect(catalog.records.map(\.name) == ["research", "default"])
            #expect(catalog.active.name == "research")                       // index zero is active, whatever its name
            #expect(catalog.active.directory == external.standardizedFileURL)
            #expect(catalog.defaultLocation == URL(fileURLWithPath: "/Volumes/moot/databases", isDirectory: true))
            #expect(catalog.record(named: "default")?.directory == URL(fileURLWithPath: "/Volumes/moot/databases/default", isDirectory: true))
            #expect(catalog.directory(forBareName: "x") == URL(fileURLWithPath: "/Volumes/moot/databases/x", isDirectory: true))
            #expect(catalog.record(named: "nope") == nil)
        }
    }

    @Test func loadRefusesMissingUnreadableAndEmpty() throws {
        try withConfiguration { data in
            let url = EstateCatalog.catalogURL
            var thrown: EstateCatalogError?
            do { _ = try EstateCatalog.load() } catch let e as EstateCatalogError { thrown = e }
            guard case .unreadableCatalog? = thrown else { Issue.record("missing file: \(String(describing: thrown))"); return }
            try "not json".write(to: url, atomically: true, encoding: .utf8)
            thrown = nil
            do { _ = try EstateCatalog.load() } catch let e as EstateCatalogError { thrown = e }
            guard case .unreadableCatalog? = thrown else { Issue.record("bad json: \(String(describing: thrown))"); return }
            try #"{"version": 1, "defaultLocation": "/d", "estates": []}"#.write(to: url, atomically: true, encoding: .utf8)
            #expect(throws: EstateCatalogError.emptyCatalog(url: url)) { try EstateCatalog.load() }
            try #"{"version": 1, "defaultLocation": "relative/x", "estates": [{"name": "default", "path": "/x"}]}"#.write(to: url, atomically: true, encoding: .utf8)
            thrown = nil
            do { _ = try EstateCatalog.load() } catch let e as EstateCatalogError { thrown = e }
            guard case .unreadableCatalog? = thrown else { Issue.record("relative default: \(String(describing: thrown))"); return }
            try #"{"version": 99, "defaultLocation": "/d", "estates": [{"name": "default", "path": "/x"}]}"#.write(to: url, atomically: true, encoding: .utf8)
            thrown = nil
            do { _ = try EstateCatalog.load() } catch let e as EstateCatalogError { thrown = e }
            guard case .unreadableCatalog? = thrown else { Issue.record("version: \(String(describing: thrown))"); return }
        }
    }

    @Test func registerAppendsAndSaves() throws {
        try withConfiguration { data in
            var catalog = try EstateCatalog.create()
            let external = URL(fileURLWithPath: "/Volumes/work/moot/research", isDirectory: true)
            try catalog.register(name: "research", directory: external)
            #expect(catalog.records.map(\.name) == ["default", "research"])
            #expect(catalog.active.name == "default")
            #expect(try fileEntries(data) == [.init(name: "default", path: catalog.directory(forBareName: "default").path),
                                              .init(name: "research", path: "/Volumes/work/moot/research")])
            #expect(try EstateCatalog.load() == catalog)
            #expect(throws: EstateCatalogError.duplicateName("research")) {
                try catalog.register(name: "research", directory: external)
            }
            for bad in ["", ".", "..", "a/b", "a\\b", "a/\u{0301}b", "a\\\u{0301}b"] {
                #expect(throws: EstateCatalogError.invalidName(bad)) { try catalog.register(name: bad, directory: external) }
            }
            #expect(catalog.records.count == 2)
        }
    }

    @Test func relocateRenameActivateRemoveEachSave() throws {
        try withConfiguration { data in
            var catalog = try EstateCatalog.create()
            try catalog.register(name: "research", directory: data.appendingPathComponent("databases/research"))

            let moved = URL(fileURLWithPath: "/Volumes/big/research", isDirectory: true)
            try catalog.relocate(name: "research", to: moved)
            #expect(try EstateCatalog.load().record(named: "research")?.directory == moved)
            #expect(throws: EstateCatalogError.unknownName("nope")) { try catalog.relocate(name: "nope", to: moved) }

            try catalog.rename("research", to: "lab")
            #expect(try EstateCatalog.load().records.map(\.name) == ["default", "lab"])
            #expect(catalog.record(named: "lab")?.directory == moved)
            #expect(throws: EstateCatalogError.duplicateName("default")) { try catalog.rename("lab", to: "default") }
            #expect(throws: EstateCatalogError.invalidName("a/b")) { try catalog.rename("lab", to: "a/b") }
            #expect(throws: EstateCatalogError.unknownName("nope")) { try catalog.rename("nope", to: "x") }

            try catalog.activate(name: "lab")
            #expect(try EstateCatalog.load().active.name == "lab")
            #expect(catalog.records.map(\.name) == ["lab", "default"])
            #expect(throws: EstateCatalogError.unknownName("nope")) { try catalog.activate(name: "nope") }

            try catalog.remove(name: "default")
            #expect(try EstateCatalog.load().records.map(\.name) == ["lab"])
            #expect(throws: EstateCatalogError.unknownName("default")) { try catalog.remove(name: "default") }
        }
    }

    /// Renaming a SQLite estate renames its `estate.json` too and keeps every other field.
    @Test func renameRewritesTheManifestName() throws {
        try withConfiguration { data in
            var catalog = try catalogRegistering("research", in: data)
            let research = try #require(catalog.record(named: "research"))
            func manifest(named name: String) -> EstateManifest {
                EstateManifest(name: name, schemaVersion: 7, formatVersion: EstateFormatVersion(major: 1, minor: 3),
                               encryption: .encrypted, created: "2026-09-08T00:00:00Z")
            }
            try EstateCatalog.writeManifest(manifest(named: "research"), to: research)

            try catalog.rename("research", to: "lab")

            let lab = try #require(catalog.record(named: "lab"))
            #expect(try EstateCatalog.readManifest(of: lab) == manifest(named: "lab"))
            #expect(try EstateCatalog.load().records.map(\.name) == ["default", "lab"])
        }
    }

    /// An `estate.json` that `readManifest` refuses for the estate `research`.
    enum RefusedManifest: CaseIterable {
        case namesAnotherEstate, unknownKey, symbolicLink

        /// The JSON read through the path. The link row's is valid for `research`:
        /// only the link itself is refused.
        var json: String {
            let name = self == .namesAnotherEstate ? "other" : "research"
            let extra = self == .unknownKey ? #","path":"/elsewhere""# : ""
            return #"{"fileVersion":1,"name":"\#(name)","schemaVersion":7,"formatVersion":{"major":1,"minor":3},"encryption":"plaintext","created":"2026-09-08T00:00:00Z"\#(extra)}"#
        }
    }

    /// A rename over a manifest the catalog refuses to read throws before anything is written.
    @Test(arguments: RefusedManifest.allCases)
    func renameRefusesAForeignManifestAndChangesNothing(_ row: RefusedManifest) throws {
        try withConfiguration { data in
            var catalog = try catalogRegistering("research", in: data)
            let record = try #require(catalog.record(named: "research"))
            try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
            let elsewhere = data.appendingPathComponent("elsewhere.json", isDirectory: false)
            let isLink = row == .symbolicLink
            try Data(row.json.utf8).write(to: isLink ? elsewhere : record.manifestURL)
            if isLink {
                try FileManager.default.createSymbolicLink(at: record.manifestURL, withDestinationURL: elsewhere)
            }

            let thrown = try catalogError { try catalog.rename("research", to: "lab") }

            #expect(isUnreadableManifest(thrown), "\(String(describing: thrown))")
            #expect(catalog.records.map(\.name) == ["default", "research"])
            #expect(try EstateCatalog.load().records.map(\.name) == ["default", "research"])
            #expect(bytes(at: record.manifestURL) == Data(row.json.utf8))
            if isLink {
                #expect(try FileManager.default.destinationOfSymbolicLink(atPath: record.manifestURL.path) == elsewhere.path)
            }
        }
    }

    /// When the catalog save fails after the manifest was rewritten, the old
    /// manifest is put back and the save's own error is thrown.
    @Test func renameWithAFailedCatalogSaveKeepsCatalogAndManifestTogether() throws {
        try withConfiguration { data in
            var catalog = try catalogRegistering("research", in: data)
            let record = try #require(catalog.record(named: "research"))
            try EstateCatalog.writeManifest(sampleManifest("research"), to: record)
            let injected = EstateCatalogError.unwritableCatalog(url: EstateCatalog.catalogURL, detail: "injected")
            var nameDuringSave: String?

            let thrown = try catalogError {
                try catalog.rename("research", to: "lab", saving: { renamed in
                    let lab = try #require(renamed.record(named: "lab"))
                    nameDuringSave = try EstateCatalog.readManifest(of: lab).name
                    throw injected
                })
            }

            #expect(nameDuringSave == "lab", "the save gets the renamed catalog, after the manifest is rewritten")
            #expect(thrown == injected)
            #expect(catalog.records.map(\.name) == ["default", "research"])
            #expect(try EstateCatalog.load().records.map(\.name) == ["default", "research"])
            #expect(try EstateCatalog.readManifest(of: record).name == "research")
        }
    }

    /// An estate with no `estate.json` is renamed in the catalog only.
    @Test func renameWithoutAManifestCreatesNoDirectory() throws {
        try withConfiguration { data in
            let directory = data.appendingPathComponent("never/created", isDirectory: true)
            var catalog = try catalogRegistering("research", at: directory, in: data)

            try catalog.rename("research", to: "lab")

            #expect(!FileManager.default.fileExists(atPath: directory.path))
            #expect(catalog.records.map(\.name) == ["default", "lab"])
            #expect(try EstateCatalog.load().records.map(\.name) == ["default", "lab"])
        }
    }
}
