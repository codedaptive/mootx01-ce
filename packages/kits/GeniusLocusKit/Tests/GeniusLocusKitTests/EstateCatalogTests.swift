// EstateCatalogTests.swift
//
// The catalog manages estatecatalog.json: create, read, update, delete of the
// registry records. The registry operations never touch an estate's files. The
// manifest is the exception: writeManifest writes an estate's estate.json and
// removeManifest deletes it, each under the gates tested in the manifest section.
//
// Coverage: one @Test per case; the test names are the index.
//
// The @Test cases live in the EstateCatalogTests+*.swift files; this file holds
// the suite and the helpers they share.
// Over 150 lines: the one shared setup file of the estate catalog tests (small-files rule 4).

import Foundation
import MootProductIdentity
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit

// Not `.serialized`: each test scopes the configuration directory to its own
// task through `EstateCatalog.$scopedConfigurationDirectory`, so tests running
// in parallel cannot see or write each other's catalog, or the real one.
@Suite("EstateCatalog")
struct EstateCatalogTests {

    func scratch() throws -> URL {
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent("estate-catalog-\(UUID().uuidString)", isDirectory: true)
            .standardizedFileURL
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }

    /// Run `body` with the catalog's configuration directory scoped, for this
    /// task only, to a fresh scratch directory, then remove the directory.
    func withConfiguration(_ body: (URL) throws -> Void) throws {
        let data = try scratch()
        defer { try? FileManager.default.removeItem(at: data) }
        try EstateCatalog.$scopedConfigurationDirectory.withValue(data) { try body(data) }
    }

    func file(_ data: URL) throws -> EstateCatalog.CatalogFile {
        try JSONDecoder().decode(EstateCatalog.CatalogFile.self,
                                 from: Data(contentsOf: EstateCatalog.catalogURL))
    }

    func fileEntries(_ data: URL) throws -> [EstateCatalog.CatalogFile.Entry] { try file(data).estates }

    /// The names in `directory`, sorted.
    func listing(_ directory: URL) throws -> [String] {
        try FileManager.default.contentsOfDirectory(atPath: directory.path).sorted()
    }

    // MARK: Mounted estates

    /// Write a catalog file by hand: `default` and `research` registered, plus
    /// the given `mounted` value spliced in verbatim (nil leaves the key out).
    func writeCatalog(_ data: URL, mounted: String?) throws {
        let mountedField = mounted.map { #", "mounted": \#($0)"# } ?? ""
        let json = """
        {"version": 1, "defaultLocation": "\(data.path)/databases", "estates": [
          {"name": "default", "path": "\(data.path)/databases/default"},
          {"name": "research", "path": "\(data.path)/databases/research"}
        ]\(mountedField)}
        """
        try json.write(to: EstateCatalog.catalogURL, atomically: true, encoding: .utf8)
    }

    /// `tmp/volumes/big/research`, registered as `research`, with a manifest
    /// declaring encryption and, when `database` is given, those bytes as its
    /// `estate.sqlite`. No key exists anywhere: the selection must not need one.
    /// Returns the registered record and the estate directory.
    func registeredEncryptedEstate(in data: URL, database: Data?) throws -> (EstateRecord, URL) {
        let directory = data.appendingPathComponent("tmp/volumes/big/research", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        var catalog = try EstateCatalog.create()
        try catalog.register(name: "research", directory: directory)
        let record = try #require(catalog.record(named: "research"))
        try EstateCatalog.writeManifest(
            EstateManifest(name: "research", schemaVersion: GeniusLocusKitSchema.version,
                           formatVersion: .current, encryption: .encrypted,
                           created: "2026-09-08T00:00:00Z"),
            to: record)
        if let database { try database.write(to: record.databaseURL) }
        return (record, directory)
    }

    /// `volumes/Big` exists and holds one file, `Marker` (the case probe's
    /// sample name); `work` is registered at `volumes/Big/Estates/Work`, which
    /// does not exist (an unmounted volume or a deleted folder). Returns the
    /// existing parent.
    func registeredAbsentEstate(in data: URL) throws -> URL {
        let real = data.appendingPathComponent("volumes/Big", isDirectory: true)
        try FileManager.default.createDirectory(at: real, withIntermediateDirectories: true)
        try Data().write(to: real.appendingPathComponent("Marker"))
        var catalog = try EstateCatalog.create()
        try catalog.register(name: "work", directory: real.appendingPathComponent("Estates/Work", isDirectory: true))
        return real
    }

    /// Whether the temporary directory's volume is case-sensitive, asked of the
    /// volume (Foundation's resource key), for the hard-link test's condition.
    static var temporaryVolumeIsCaseSensitive: Bool {
        (try? FileManager.default.temporaryDirectory
            .resourceValues(forKeys: [.volumeSupportsCaseSensitiveNamesKey]).volumeSupportsCaseSensitiveNames) == true
    }

    /// `tmp/real/work`: a real estate directory holding a regular `estate.sqlite`
    /// and, when `manifest` is true, a valid `estate.json` for an estate named
    /// `work`. `tmp/links/work` is a symbolic link to it. Returns both paths.
    func estateBehindLink(in data: URL, manifest: Bool) throws -> (real: URL, link: URL) {
        let real = data.appendingPathComponent("tmp/real/work", isDirectory: true)
        try FileManager.default.createDirectory(at: real, withIntermediateDirectories: true)
        try Data("x".utf8).write(to: real.appendingPathComponent("estate.sqlite"))
        if manifest {
            try EstateCatalog.writeManifest(
                EstateManifest(name: "work", schemaVersion: GeniusLocusKitSchema.version,
                               formatVersion: .current, encryption: .plaintext,
                               created: "2026-09-08T00:00:00Z"),
                to: EstateRecord(name: "work", directory: real))
        }
        let links = data.appendingPathComponent("tmp/links", isDirectory: true)
        try FileManager.default.createDirectory(at: links, withIntermediateDirectories: true)
        let link = links.appendingPathComponent("work", isDirectory: true)
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: real)
        return (real, link)
    }

    /// The catalog error `body` throws, or nil when it returns. Any other error
    /// propagates and fails the test.
    func catalogError(_ body: () throws -> Void) throws -> EstateCatalogError? {
        do {
            try body()
            return nil
        } catch let error as EstateCatalogError {
            return error
        }
    }

    /// True when `error` refuses an estate whose directory is itself a symbolic link.
    func isSymlinkRefusal(_ error: EstateCatalogError?) -> Bool {
        guard case .unreadableEstateManifest(_, let detail)? = error else { return false }
        return detail.contains("is a symbolic link, not an estate directory")
    }

    /// The `detail` of an unreadable-manifest refusal, or nil for any other outcome.
    func unreadableDetail(_ error: EstateCatalogError?) -> String? {
        guard case .unreadableEstateManifest(_, let detail)? = error else { return nil }
        return detail
    }

    // MARK: Removing an estate's manifest

    /// A valid plaintext manifest for an estate named `name`, at the current schema.
    func sampleManifest(_ name: String) -> EstateManifest {
        EstateManifest(name: name, schemaVersion: GeniusLocusKitSchema.version,
                       formatVersion: .current, encryption: .plaintext,
                       created: "2026-09-08T00:00:00Z")
    }

    /// A catalog in `data` with `name` registered at `directory` (by default
    /// `databases/<name>`) on `backend`. Only the catalog file is written; the
    /// estate directory is the caller's to make.
    func catalogRegistering(_ name: String, at directory: URL? = nil, in data: URL,
                                    backend: EstateBackend = .sqlite) throws -> EstateCatalog {
        var catalog = try EstateCatalog.create()
        try catalog.register(name: name,
                             directory: directory ?? data.appendingPathComponent("databases/\(name)", isDirectory: true),
                             backend: backend)
        return catalog
    }

    /// True when `url` is a symbolic link, whether or not its target exists.
    func isSymbolicLink(_ url: URL) -> Bool {
        let attributes = try? FileManager.default.attributesOfItem(atPath: url.path)
        return attributes?[.type] as? FileAttributeType == .typeSymbolicLink
    }

    /// True when `error` is an unreadable-manifest refusal. Only the case is matched.
    func isUnreadableManifest(_ error: EstateCatalogError?) -> Bool {
        guard case .unreadableEstateManifest? = error else { return false }
        return true
    }

    // MARK: Removing only the inspected record's manifest

    /// The bytes at `url`, or nil when nothing is there or it cannot be read.
    func bytes(at url: URL) -> Data? {
        try? Data(contentsOf: url)
    }

    /// The inode number of the file at `url`, or nil when nothing is there. An
    /// atomic save writes a new file and renames it over the old, so a save
    /// changes it even when the bytes are equal.
    func fileNumber(at url: URL) -> UInt64? {
        ((try? FileManager.default.attributesOfItem(atPath: url.path))?[.systemFileNumber] as? NSNumber)?.uint64Value
    }

    /// The bytes at each of `urls`, in order; nil for absent or unreadable files.
    func bytes(at urls: [URL]) -> [Data?] {
        urls.map { bytes(at: $0) }
    }

    /// A valid plaintext manifest for `name` with the supplied `created` stamp;
    /// distinct stamps distinguish manifests of the same name byte for byte.
    func stampedManifest(_ name: String, created: String) -> EstateManifest {
        EstateManifest(name: name, schemaVersion: GeniusLocusKitSchema.version,
                       formatVersion: .current, encryption: .plaintext, created: created)
    }

    /// The two-directory fixture for the destructive cases. `work` is registered
    /// at `databases/work-a`, which holds a manifest and a notes file.
    /// `elsewhere/work-b` holds a second manifest, with different bytes, and its
    /// own notes file; nothing registers it yet. Returns the record the caller
    /// inspected and the second directory.
    func inspectedAndSecondDirectory(in data: URL) throws -> (inspected: EstateRecord, second: URL) {
        let first = data.appendingPathComponent("databases/work-a", isDirectory: true)
        let second = data.appendingPathComponent("elsewhere/work-b", isDirectory: true)
        let catalog = try catalogRegistering("work", at: first, in: data)
        let inspected = try #require(catalog.record(named: "work"))
        try EstateCatalog.writeManifest(sampleManifest("work"), to: inspected)
        try Data("a-notes".utf8).write(to: first.appendingPathComponent("notes.txt", isDirectory: false))
        try EstateCatalog.writeManifest(stampedManifest("work", created: "2026-10-01T00:00:00Z"),
                                        to: EstateRecord(name: "work", directory: second))
        try Data("b-notes".utf8).write(to: second.appendingPathComponent("notes.txt", isDirectory: false))
        return (inspected, second)
    }

    /// The name and the two directory paths of a `recordMismatch` refusal, each
    /// path as its UTF-8 bytes, or nil for any other outcome.
    func mismatchPaths(_ error: EstateCatalogError?) -> (name: String, expected: [UInt8], actual: [UInt8])? {
        guard case .recordMismatch(let name, let expectedDirectory, let actualDirectory)? = error else { return nil }
        return (name, Array(expectedDirectory.path.utf8), Array(actualDirectory.path.utf8))
    }

    /// True when `text` holds the UTF-8 bytes of `needle`. Byte matching, so a
    /// canonically equivalent spelling is not mistaken for the needle.
    func containsBytes(_ text: String, _ needle: String) -> Bool {
        Data(text.utf8).range(of: Data(needle.utf8)) != nil
    }

    /// The composed form of `path` if its bytes differ, otherwise its decomposed
    /// form. The caller checks that the fixture admits a distinct UTF-8 spelling.
    func oppositeSpelling(of path: String) -> String {
        let composed = path.precomposedStringWithCanonicalMapping
        return composed.utf8.elementsEqual(path.utf8) ? path.decomposedStringWithCanonicalMapping : composed
    }

    /// The UTF-8 bytes of `text` in hex, for a fixture message that shows a spelling.
    func utf8Hex(_ text: String) -> String {
        text.utf8.map { String(format: "%02X", $0) }.joined(separator: " ")
    }
}
