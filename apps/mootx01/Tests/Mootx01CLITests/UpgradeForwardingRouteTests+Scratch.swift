// UpgradeForwardingRouteTests+Scratch.swift
//
// UpgradeForwardingRouteTests' scratch catalog and home, the read-only estate directory,
// the stub binary, and the check on the install footprint.

#if os(macOS)
import ArgumentParser
import Foundation
@_spi(Testing) import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import MootInstallerCore
@testable import mootx01

extension DrainClosesEstateTests.UpgradeForwardingRouteTests {
    /// A scratch catalog plus a named registered record, with no database or keyfile,
    /// and a scratch home directory beside it.
    struct Scratch {
        let root: URL
        let home: URL
        let previous: URL?
        let record: EstateRecord

        /// Register an absent SQLite estate whose manifest declares `posture` at `format`. The
        /// custody tests take the defaults, an encrypted declaration at the current format; the
        /// declaration-repair gates pass a plaintext declaration at `.v1_18`.
        init(posture: EstateManifest.Encryption = .encrypted, format: EstateFormatVersion = .current) throws {
            root = FileManager.default.temporaryDirectory.appendingPathComponent("upgrade-forwarding-\(UUID().uuidString)")
            home = root.appendingPathComponent("home")
            previous = EstateCatalog.configurationDirectoryOverride
            let config = root.appendingPathComponent("config")
            try FileManager.default.createDirectory(at: config, withIntermediateDirectories: true)
            try FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
            EstateCatalog.configurationDirectoryOverride = config
            do {
                var catalog = try EstateCatalog.open()
                let directory = root.appendingPathComponent("estates/absent")
                try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
                try catalog.register(name: "absent", directory: directory, backend: .sqlite)
                record = EstateRecord(name: "absent", directory: directory, backend: .sqlite)
                try EstateCatalog.writeManifest(EstateManifest(name: record.name,
                    schemaVersion: GeniusLocusKitSchema.version, formatVersion: format,
                    encryption: posture, created: "2026-10-26T00:00:00Z"), to: record)
            } catch {
                EstateCatalog.configurationDirectoryOverride = previous
                try? FileManager.default.removeItem(at: root)
                throw error
            }
        }

        /// Restore the estate directory's mode and the catalog override, then remove only this
        /// fixture's files. The mode goes back first, because a read-only directory cannot be emptied.
        func tearDown() {
            // 0o755 is the mode a new directory gets, so write access is back for the removal.
            try? FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: record.directory.path)
            EstateCatalog.configurationDirectoryOverride = previous
            try? FileManager.default.removeItem(at: root)
        }
    }

    /// Make the scratch estate directory read-only, so the real `removeManifest` cannot unlink
    /// estate.json and fails with `unwritableCatalog`. Scratch.tearDown restores the mode.
    /// Returns the manifest's bytes as found, for the unchanged-bytes assertion.
    static func lockEstateDirectory(_ scratch: Scratch) throws -> Data {
        let before = try Data(contentsOf: scratch.record.manifestURL)
        // 0o555: read and traverse for everyone, write for nobody, so the unlink of estate.json fails.
        try FileManager.default.setAttributes([.posixPermissions: 0o555], ofItemAtPath: scratch.record.directory.path)
        try #require(!FileManager.default.isWritableFile(atPath: scratch.record.directory.path),
                     "the estate directory must refuse writes for this gate")
        return before
    }

    /// The install-side files of one home that `placeBinary` writes, as (exists, size, modified):
    /// compared before and after a run to show the real home was not touched.
    static func installFootprint(home: URL) -> [String: [String]] {
        let urls = [MootPaths.installedBinaryURL(homeDirectory: home), MootPaths.binarySymlinkURL(homeDirectory: home),
                    MootPaths.proxySymlinkURL(homeDirectory: home), MootPaths.botLinkSymlinkURL(homeDirectory: home)]
        var footprint: [String: [String]] = [:]
        for url in urls {
            let attributes = try? FileManager.default.attributesOfItem(atPath: url.path)
            footprint[url.path] = attributes.map {
                ["\($0[.size] ?? "")", "\($0[.modificationDate] ?? "")", "\($0[.systemFileNumber] ?? "")"]
            } ?? ["absent"]
        }
        return footprint
    }

    /// Write a scratch stub "binary" for `--from` and return its URL. `script` is the whole
    /// file; it is made executable so placement copies an executable file.
    static func writeStubBinary(_ scratch: Scratch, script: String) throws -> URL {
        let source = scratch.root.appendingPathComponent("stub-mootx01")
        try script.write(to: source, atomically: true, encoding: .utf8)
        // 0o755: placement copies an executable file, as a real build is.
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: source.path)
        return source
    }
}
#endif
