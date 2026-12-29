// EstateCatalogTests+ManifestAndLinks.swift
// EstateCatalogTests: register-from-value, the estate manifest, rogue manifests and symbolic-linked estate directories (suite declared in EstateCatalogTests.swift).

import Foundation
import MootProductIdentity
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit

extension EstateCatalogTests {
    @Test func registerFromValueLandsWhereDbWouldLook() throws {
        try withConfiguration { data in
            var catalog = try EstateCatalog.create()
            try catalog.register("research")
            #expect(catalog.record(named: "research")?.directory == catalog.directory(forBareName: "research"))
            #expect(catalog.record(named: "research")?.directory.path == data.standardizedFileURL.path + "/databases/research")
            try catalog.register("/Volumes/big/lab")
            #expect(catalog.record(named: "lab")?.directory == URL(fileURLWithPath: "/Volumes/big/lab", isDirectory: true))
            #expect(try EstateCatalog.open(selecting: "lab").active.kind == .registered)
            #expect(throws: EstateCatalogError.duplicateName("lab")) { try catalog.register("/other/lab") }
        }
    }

    @Test func moveDefaultRefusesInThisVersion() throws {
        try withConfiguration { data in
            var catalog = try EstateCatalog.create()
            let before = try file(data)
            #expect(throws: EstateCatalogError.notAvailableInThisVersion(operation: "moveDefault")) {
                try catalog.moveDefault(to: URL(fileURLWithPath: "/Volumes/big/moot", isDirectory: true))
            }
            #expect(try file(data) == before)
            #expect(catalog.defaultLocation == EstateCatalog.initialDefaultLocation)
        }
    }

    @Test func estateManifestRoundTripsInsideTheEstateDirectory() throws {
        try withConfiguration { data in
            let record = EstateRecord(name: "barnone", directory: data.appendingPathComponent("foo/bar/barnone"), kind: .transient)
            let written = EstateManifest(name: "barnone", schemaVersion: GeniusLocusKitSchema.version,
                                              formatVersion: .current, encryption: .plaintext,
                                              created: "2026-09-08T00:00:00Z")
            try EstateCatalog.writeManifest(written, to: record)
            #expect(FileManager.default.fileExists(atPath: record.manifestURL.path))
            #expect(record.manifestURL.path.hasSuffix("/foo/bar/barnone/estate.json"))
            let read = try EstateCatalog.readManifest(of: record)
            #expect(read == written)
            #expect(read.fileVersion == EstateManifest.currentFileVersion)
            #expect(read.formatVersion == .current)
            #expect(try FileManager.default.contentsOfDirectory(atPath: record.directory.path) == ["estate.json"])
            #expect(try FileManager.default.contentsOfDirectory(atPath: record.directory.deletingLastPathComponent().path) == ["barnone"])
            try #"{"fileVersion":1,"name":"barnone","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"off","created":"2026-09-08T00:00:00Z"}"#
                .write(to: record.manifestURL, atomically: true, encoding: .utf8)
            #expect(try EstateCatalog.readManifest(of: record).encryption == .off)
        }
    }

    @Test("Only a zero-byte manifest file is empty", arguments: [
        (Data(), true), (Data("{}".utf8), false), (nil, false),
    ] as [(Data?, Bool)])
    func manifestIsEmptyAnswersByFile(contents: Data?, expected: Bool) throws {
        try withConfiguration { data in
            let record = EstateRecord(name: "a", directory: data)
            try contents?.write(to: record.manifestURL)
            #expect(EstateCatalog.manifestIsEmpty(record) == expected)
        }
    }

    @Test func estateManifestRefusesMissingForeignAndRenamed() throws {
        try withConfiguration { data in
            let record = EstateRecord(name: "a", directory: data.appendingPathComponent("a"))
            var thrown: EstateCatalogError?
            do { _ = try EstateCatalog.readManifest(of: record) } catch let e as EstateCatalogError { thrown = e }
            guard case .unreadableEstateManifest? = thrown else { Issue.record("missing: \(String(describing: thrown))"); return }
            // Written for one name, read through a record of another: refused both ways.
            let cfg = EstateManifest(name: "a", schemaVersion: 1, formatVersion: .current,
                                          encryption: .encrypted, created: "2026-09-08T00:00:00Z")
            try EstateCatalog.writeManifest(cfg, to: record)
            let renamed = EstateRecord(name: "b", directory: record.directory)
            thrown = nil
            do { _ = try EstateCatalog.readManifest(of: renamed) } catch let e as EstateCatalogError { thrown = e }
            guard case .unreadableEstateManifest? = thrown else { Issue.record("renamed: \(String(describing: thrown))"); return }
            thrown = nil
            do { try EstateCatalog.writeManifest(cfg, to: renamed) } catch let e as EstateCatalogError { thrown = e }
            guard case .unreadableEstateManifest? = thrown else { Issue.record("foreign write: \(String(describing: thrown))"); return }
        }
    }

    /// Twin of Rust transient_attach_treats_a_zero_length_manifest_as_none.
    @Test func transientAttachTreatsAZeroLengthManifestAsNone() throws {
        try withConfiguration { data in
            _ = try EstateCatalog.create()
            let dir = data.appendingPathComponent("tmp/scratch", isDirectory: true)
            try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
            let manifestURL = dir.appendingPathComponent("estate.json")
            try Data().write(to: manifestURL)
            #expect((try? EstateCatalog.open(selecting: dir.path))?.active.name == "scratch")

            let elsewhere = data.appendingPathComponent("elsewhere.sqlite")
            try Data("x".utf8).write(to: elsewhere)
            try FileManager.default.createSymbolicLink(at: dir.appendingPathComponent("estate.sqlite"), withDestinationURL: elsewhere)
            let refused = try catalogError { _ = try EstateCatalog.open(selecting: dir.path) }
            #expect(unreadableDetail(refused)?.contains("symbolic link") == true)
        }
    }

    @Test func transientAttachRefusesARogueManifest() throws {
        try withConfiguration { data in
            _ = try EstateCatalog.create()
            let dir = data.appendingPathComponent("tmp/scratch", isDirectory: true)
            try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
            let manifestURL = dir.appendingPathComponent("estate.json")

            // A manifest for a different estate: refused.
            try #"{"fileVersion":1,"name":"other","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"plaintext","created":"2026-09-08T00:00:00Z"}"#
                .write(to: manifestURL, atomically: true, encoding: .utf8)
            var thrown: EstateCatalogError?
            do { _ = try EstateCatalog.open(selecting: dir.path) } catch let e as EstateCatalogError { thrown = e }
            guard case .unreadableEstateManifest? = thrown else { Issue.record("other name: \(String(describing: thrown))"); return }

            // The right name but an extra key that could redirect: refused.
            try #"{"fileVersion":1,"name":"scratch","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"plaintext","created":"2026-09-08T00:00:00Z","path":"/elsewhere"}"#
                .write(to: manifestURL, atomically: true, encoding: .utf8)
            thrown = nil
            do { _ = try EstateCatalog.open(selecting: dir.path) } catch let e as EstateCatalogError { thrown = e }
            guard case .unreadableEstateManifest(_, let detail)? = thrown, detail.contains("path") else {
                Issue.record("extra key: \(String(describing: thrown))"); return
            }

            // A correct manifest: attached.
            try #"{"fileVersion":1,"name":"scratch","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"plaintext","created":"2026-09-08T00:00:00Z"}"#
                .write(to: manifestURL, atomically: true, encoding: .utf8)
            #expect(try EstateCatalog.open(selecting: dir.path).active.name == "scratch")

            // A database that is a symlink to somewhere else: refused, manifest or not.
            let elsewhere = data.appendingPathComponent("elsewhere.sqlite")
            try Data("x".utf8).write(to: elsewhere)
            try FileManager.default.createSymbolicLink(at: dir.appendingPathComponent("estate.sqlite"), withDestinationURL: elsewhere)
            thrown = nil
            do { _ = try EstateCatalog.open(selecting: dir.path) } catch let e as EstateCatalogError { thrown = e }
            guard case .unreadableEstateManifest(_, let symlinkDetail)? = thrown, symlinkDetail.contains("symbolic link") else {
                Issue.record("symlink: \(String(describing: thrown))"); return
            }
            try FileManager.default.removeItem(at: manifestURL)
            thrown = nil
            do { _ = try EstateCatalog.open(selecting: dir.path) } catch let e as EstateCatalogError { thrown = e }
            guard case .unreadableEstateManifest? = thrown else { Issue.record("symlink without manifest: \(String(describing: thrown))"); return }
        }
    }

    /// An estate directory that is itself a symbolic link is refused, although
    /// the link resolves to a valid estate. Every reader that checks a record's
    /// files refuses it: `verifyFilesStayInside`; `readManifest`, which runs that
    /// check last, after the manifest has otherwise passed; and `open(selecting:)`
    /// attaching a transient at the link path, which reads the manifest through it.
    @Test func symbolicLinkedEstateDirectoryIsRefusedByEveryReader() throws {
        try withConfiguration { data in
            _ = try EstateCatalog.create()
            let (_, link) = try estateBehindLink(in: data, manifest: true)
            let record = EstateRecord(name: "work", directory: link)

            let fromVerifier = try catalogError { try EstateCatalog.verifyFilesStayInside(record) }
            #expect(unreadableDetail(fromVerifier) == "'\(link.standardizedFileURL.path)' is a symbolic link, not an estate directory",
                    "verifyFilesStayInside: \(String(describing: fromVerifier))")

            let fromManifest = try catalogError { _ = try EstateCatalog.readManifest(of: record) }
            #expect(isSymlinkRefusal(fromManifest), "readManifest: \(String(describing: fromManifest))")

            let fromAttach = try catalogError { _ = try EstateCatalog.open(selecting: link.path) }
            #expect(isSymlinkRefusal(fromAttach), "open(selecting:): \(String(describing: fromAttach))")
        }
    }

    /// The same link named with a trailing separator is refused too. This guards
    /// the public entry points: `open(selecting:)` given `link/`, and a `URL` built
    /// with a trailing slash. `URL.path` drops that separator before the verifier
    /// stats the directory, so the verifier has no strip of its own to guard. A
    /// stat of `link/` would follow the link and see the target instead.
    @Test func symbolicLinkedEstateDirectoryWithTrailingSeparatorIsRefused() throws {
        try withConfiguration { data in
            _ = try EstateCatalog.create()
            let (_, link) = try estateBehindLink(in: data, manifest: true)
            let slashed = URL(fileURLWithPath: link.path + "/", isDirectory: true)
            let record = EstateRecord(name: "work", directory: slashed)

            let fromVerifier = try catalogError { try EstateCatalog.verifyFilesStayInside(record) }
            #expect(isSymlinkRefusal(fromVerifier), "verifyFilesStayInside: \(String(describing: fromVerifier))")
            // URL.path drops the trailing separator, so the detail must carry none.
            #expect(unreadableDetail(fromVerifier) == "'\(link.standardizedFileURL.path)' is a symbolic link, not an estate directory")

            let fromAttach = try catalogError { _ = try EstateCatalog.open(selecting: link.path + "/") }
            #expect(isSymlinkRefusal(fromAttach), "open(selecting:): \(String(describing: fromAttach))")
        }
    }

    /// A link to a directory with no manifest is refused when attached. With no
    /// `estate.json` to read, `open(selecting:)` falls through to
    /// `verifyFilesStayInside` on the transient record, which must refuse the link.
    @Test func symbolicLinkToADirectoryWithoutManifestIsRefused() throws {
        try withConfiguration { data in
            _ = try EstateCatalog.create()
            let (_, link) = try estateBehindLink(in: data, manifest: false)
            let fromAttach = try catalogError { _ = try EstateCatalog.open(selecting: link.path) }
            #expect(isSymlinkRefusal(fromAttach), "open(selecting:): \(String(describing: fromAttach))")
        }
    }

    /// Control: the real directory, reached by its real path and not through a
    /// link, still verifies and attaches. The link refusal must not catch it.
    @Test func realEstateDirectoryStillAttachesAndVerifies() throws {
        try withConfiguration { data in
            _ = try EstateCatalog.create()
            let (real, _) = try estateBehindLink(in: data, manifest: true)
            try EstateCatalog.verifyFilesStayInside(EstateRecord(name: "work", directory: real))
            let attached = try EstateCatalog.open(selecting: real.path)
            #expect(attached.active.kind == .transient)
            #expect(attached.active.name == "work")
            #expect(attached.active.directory.path == real.standardizedFileURL.path)
        }
    }

    /// Parity with the Rust vector of the same meaning: a directory that does not
    /// exist yet is not refused by the link rule. Nothing at the path can be a
    /// link, so the verifier passes it.
    @Test func missingEstateDirectoryIsNotRefusedByVerifier() throws {
        try withConfiguration { data in
            _ = try EstateCatalog.create()
            let missing = data.appendingPathComponent("tmp/missing/work", isDirectory: true)
            let refused = try catalogError { try EstateCatalog.verifyFilesStayInside(EstateRecord(name: "work", directory: missing)) }
            #expect(refused == nil, "verifyFilesStayInside: \(String(describing: refused))")
        }
    }
}
