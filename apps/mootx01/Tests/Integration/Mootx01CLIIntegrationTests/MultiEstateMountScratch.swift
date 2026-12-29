// MultiEstateMountScratch.swift
//
// The scratch catalog area the multi-estate mount and serve suites of this target run in.

#if os(macOS)
import ArgumentParser
import Foundation
import MootInstallerCore
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

/// One test's scratch area, inside the test case's catalog scope (`.catalogScope`): the
/// scope's root is `root`, its bound configuration directory holds the catalog, and
/// `estates/` holds the estates the test registers. `tearDown` removes the tree, so a
/// second scratch made later in the same test starts from an empty catalog.
///
/// The catalog starts with four estates:
///   default  active, its directory is not created (never opened by these tests)
///   alpha    registered, manifest present
///   beta     registered, manifest present
///   bare     registered, directory present, no `estate.json`
struct MultiEstateMountScratch {
    let root: URL
    let estates: URL

    /// - Throws: `FormatStampFixtureError` when no `.catalogScope` is bound, so the
    ///   catalog would be the user's own.
    init() throws {
        guard let root = CatalogScope.root,
              let configuration = EstateCatalog.scopedConfigurationDirectory else {
            throw FormatStampFixtureError(
                "MultiEstateMountScratch needs the .catalogScope trait on its suite or test")
        }
        let estates = root.appendingPathComponent("estates", isDirectory: true)
        try FileManager.default.createDirectory(at: configuration, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: estates, withIntermediateDirectories: true)
        self.root = root
        self.estates = estates
        do {
            _ = try EstateCatalog.create()
            try addEstate("alpha", manifest: true)
            try addEstate("beta", manifest: true)
            try addEstate("bare", manifest: false)
        } catch {
            tearDown()
            throw error
        }
    }

    /// Remove the scratch tree, the catalog with it; the next `init` in this scope
    /// recreates the configuration directory empty.
    func tearDown() {
        try? FileManager.default.removeItem(at: root)
    }

    /// The catalog file's bytes as they are on disk now.
    func catalogBytes() throws -> Data {
        try Data(contentsOf: EstateCatalog.catalogURL)
    }

    /// The catalog as it is on disk now.
    func load() throws -> EstateCatalog {
        try EstateCatalog.load()
    }

    /// The `<dir>/<name>` value that names an estate of this scratch area as a path.
    /// Every `--db` or `--mount` value that contains a slash is a path selector.
    func selector(_ name: String) -> String {
        estates.appendingPathComponent(name).path
    }

    /// The directory the catalog records for `name`, as the commands print it.
    func directoryPath(of name: String) throws -> String {
        guard let record = try load().record(named: name) else {
            throw CocoaError(.fileReadUnknown)
        }
        return record.directory.path
    }

    func removeDirectory(of name: String) throws -> String {
        let directory = try directoryPath(of: name)
        try FileManager.default.removeItem(atPath: directory)
        return directory
    }

    /// Register `name` at `estates/<name>` and, when `manifest` is set, write a
    /// plaintext `estate.json` without creating a database. An existing plaintext
    /// database can still trigger a Keychain attributes probe in the encryption-pending check.
    @discardableResult
    func addEstate(_ name: String, manifest: Bool) throws -> EstateRecord {
        let directory = estates.appendingPathComponent(name, isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        var catalog = try EstateCatalog.load()
        try catalog.register(name: name, directory: directory)
        guard let record = catalog.record(named: name) else {
            throw CocoaError(.fileReadUnknown)
        }
        if manifest {
            try EstateCatalog.writeManifest(
                EstateManifest(name: name, schemaVersion: GeniusLocusKitSchema.version,
                               formatVersion: .current, encryption: .plaintext,
                               created: "2026-10-14T00:00:00Z"),
                to: record)
        }
        return record
    }

    /// Mount `name` in the catalog file, as `db mount` would, to set up a starting state.
    func setMounted(_ name: String) throws {
        var catalog = try EstateCatalog.load()
        try catalog.mount(name: name)
    }

    /// Make `name` the active estate in the catalog file, as `db open` would.
    func activate(_ name: String) throws {
        var catalog = try EstateCatalog.load()
        try catalog.activate(name: name)
    }
}

#endif
