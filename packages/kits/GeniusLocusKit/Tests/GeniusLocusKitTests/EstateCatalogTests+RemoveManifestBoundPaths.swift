// EstateCatalogTests+RemoveManifestBoundPaths.swift
// EstateCatalogTests: removing only the inspected record's manifest: refusal precedence and directory equivalence (suite declared in EstateCatalogTests.swift).

import Foundation
import MootProductIdentity
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit

extension EstateCatalogTests {
    /// The registered directory is a regular file, so an lstat beneath it fails
    /// with "not a directory". The expected record names another directory. The
    /// mismatch is decided before any filesystem inspection, so the call refuses
    /// with the mismatch, not an unreadable-manifest error, and the file stays.
    @Test func remove_manifest_bound_filesystem_error_precedence() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let inspected = try #require(catalog.record(named: "work"))
            try FileManager.default.createDirectory(at: inspected.directory.deletingLastPathComponent(),
                                                    withIntermediateDirectories: true)
            try Data("not a directory".utf8).write(to: inspected.directory)
            let spelled = URL(fileURLWithPath: data.path + "/elsewhere/./work-c", isDirectory: true)
            let expected = try JSONDecoder().decode(EstateRecord.self, from: Data("""
                {"name":"work","directory":"\(spelled.absoluteString)","kind":"registered","backend":{"kind":"sqlite"}}
                """.utf8))
            #expect(expected.directory.path.contains("/./"), "fixture: the expected spelling retains its dot component")

            let error = try catalogError { try catalog.removeManifest(of: expected) }

            #expect(bytes(at: inspected.directory) == Data("not a directory".utf8), "the file at the directory path changed")
            let refusal = try #require(mismatchPaths(error), "\(String(describing: error))")
            #expect(refusal.name == "work")
            #expect(refusal.expected == Array(expected.directory.path.utf8))
            #expect(refusal.actual == Array(inspected.directory.path.utf8))
        }
    }

    /// The registered directory holds a database file, which on its own refuses
    /// with `databaseFilePresent`. The expected record names another directory.
    /// The mismatch is decided first, so the database must not be what answers.
    @Test func remove_manifest_bound_database_present_precedence() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let inspected = try #require(catalog.record(named: "work"))
            try EstateCatalog.writeManifest(sampleManifest("work"), to: inspected)
            let manifestBytes = try #require(bytes(at: inspected.manifestURL))
            try Data("db".utf8).write(to: inspected.databaseURL)
            let expected = EstateRecord(name: "work", directory: data.appendingPathComponent("elsewhere/work-c", isDirectory: true))

            let error = try catalogError { try catalog.removeManifest(of: expected) }

            #expect(bytes(at: inspected.manifestURL) == manifestBytes, "the manifest was removed or changed")
            #expect(bytes(at: inspected.databaseURL) == Data("db".utf8), "the database file changed")
            #expect(error == EstateCatalogError.recordMismatch(
                name: expected.name, expectedDirectory: expected.directory,
                actualDirectory: inspected.directory))
        }
    }

    /// The expected transient record is named `scratch7`, nothing registered
    /// carries that name, and a manifest sits in its directory. The unknown name
    /// is what the call reports, ahead of any directory or backend check.
    @Test func remove_manifest_bound_unknown_name_precedence() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let scratch = EstateRecord(name: "scratch7",
                                       directory: data.appendingPathComponent("elsewhere/scratch7", isDirectory: true),
                                       kind: .transient)
            try EstateCatalog.writeManifest(sampleManifest("scratch7"), to: scratch)
            let manifestBytes = try #require(bytes(at: scratch.manifestURL))

            let error = try catalogError { try catalog.removeManifest(of: scratch) }

            #expect(bytes(at: scratch.manifestURL) == manifestBytes, "the transient manifest was removed or changed")
            #expect(error == EstateCatalogError.unknownName("scratch7"))
        }
    }

    /// The decoded expected directory spells the registered one with `.` and
    /// `..` segments. Decoding bypasses the initialiser, so the removal boundary
    /// must normalise it and remove that record's manifest and nothing else.
    @Test func remove_manifest_bound_lexical_directory_equivalence() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let inspected = try #require(catalog.record(named: "work"))
            try EstateCatalog.writeManifest(sampleManifest("work"), to: inspected)
            let notes = inspected.directory.appendingPathComponent("notes.txt", isDirectory: false)
            try Data("notes".utf8).write(to: notes)
            let before = try listing(inspected.directory)
            let spelled = URL(fileURLWithPath: data.path + "/databases/./other/../work", isDirectory: true)
            let expected = try JSONDecoder().decode(EstateRecord.self, from: Data("""
                {"name":"work","directory":"\(spelled.absoluteString)","kind":"registered","backend":{"kind":"sqlite"}}
                """.utf8))
            #expect(expected.directory.path != inspected.directory.path, "fixture: decoding preserves the unnormalised spelling")
            #expect(expected.directory.standardized.path == inspected.directory.path,
                    "fixture: the spelling normalises to the registered directory")

            try catalog.removeManifest(of: expected)

            #expect(!FileManager.default.fileExists(atPath: inspected.manifestURL.path))
            #expect(try listing(inspected.directory) == before.filter { $0 != EstateCatalogNames.manifest })
            #expect(bytes(at: notes) == Data("notes".utf8), "the notes file changed")
        }
    }

    /// The decoded expected directory climbs above the filesystem root: one or
    /// three `..` segments sit directly after `/`, before the registered path. A
    /// `..` directly under the root names the root itself, so each spelling names
    /// the registered directory. The removal removes that record's manifest and
    /// changes nothing else, and does not create the database.
    @Test func remove_manifest_bound_above_root_directory_equivalence() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let inspected = try #require(catalog.record(named: "work"))
            let actual = inspected.directory.standardized.path
            let notes = inspected.directory.appendingPathComponent("notes.txt", isDirectory: false)
            let watched = [EstateCatalog.catalogURL, notes]

            for parents in [1, 3] {
                try EstateCatalog.writeManifest(sampleManifest("work"), to: inspected)
                try Data("notes".utf8).write(to: notes)
                let listingBefore = try listing(inspected.directory)
                let before = bytes(at: watched)
                #expect(before.allSatisfy { $0 != nil }, "parents \(parents): the fixture holds every watched file")
                let climb = String(repeating: "../", count: parents)
                let spelled = URL(fileURLWithPath: "/\(climb)\(actual.dropFirst())", isDirectory: true)
                let expected = try JSONDecoder().decode(EstateRecord.self, from: Data("""
                    {"name":"work","directory":"\(spelled.absoluteString)","kind":"registered","backend":{"kind":"sqlite"}}
                    """.utf8))
                #expect(expected.directory.path.hasPrefix("/\(climb)"),
                        "fixture: the raw spelling keeps \(parents) parent(s): \(expected.directory.path)")
                #expect(expected.directory.path != actual, "fixture: decoding keeps the unnormalised spelling")
                #expect(EstateCatalog.lexicalDirectoryPath(expected.directory.path).utf8.elementsEqual(actual.utf8),
                        "fixture: the spelling normalises to the registered directory")

                try catalog.removeManifest(of: expected)

                #expect(!FileManager.default.fileExists(atPath: inspected.manifestURL.path),
                        "parents \(parents): the manifest was kept")
                #expect(try listing(inspected.directory) == listingBefore.filter { $0 != EstateCatalogNames.manifest },
                        "parents \(parents): a file other than the manifest changed")
                #expect(bytes(at: watched) == before, "parents \(parents): the catalog or the notes file changed")
                #expect(!FileManager.default.fileExists(atPath: inspected.databaseURL.path),
                        "parents \(parents): the database was created")
            }
        }
    }

    @Test func remove_manifest_bound_space_directory_matches() throws {
        try withConfiguration { data in
            let directory = URL(fileURLWithPath: data.path + "/databases/a b", isDirectory: true)
            let catalog = try catalogRegistering("work", at: directory, in: data)
            let registered = try #require(catalog.record(named: "work"))
            try EstateCatalog.writeManifest(sampleManifest("work"), to: registered)
            let notes = registered.directory.appendingPathComponent("notes.txt", isDirectory: false)
            try Data("notes".utf8).write(to: notes)
            let before = try listing(registered.directory)
            let watched = [EstateCatalog.catalogURL, notes]
            let watchedBytes = bytes(at: watched)
            #expect(watchedBytes.allSatisfy { $0 != nil })
            #expect(registered.directory.lastPathComponent == "a b")
            #expect(!FileManager.default.fileExists(atPath: registered.databaseURL.path))

            try catalog.removeManifest(of: registered)

            #expect(!FileManager.default.fileExists(atPath: registered.manifestURL.path))
            #expect(try listing(registered.directory) == before.filter { $0 != EstateCatalogNames.manifest })
            #expect(bytes(at: watched) == watchedBytes)
            #expect(!FileManager.default.fileExists(atPath: registered.databaseURL.path))
        }
    }

    @Test func remove_manifest_bound_literal_percent_directory_mismatch() throws {
        try withConfiguration { data in
            let directory = URL(fileURLWithPath: data.path + "/databases/a b", isDirectory: true)
            let catalog = try catalogRegistering("work", at: directory, in: data)
            let registered = try #require(catalog.record(named: "work"))
            try EstateCatalog.writeManifest(sampleManifest("work"), to: registered)
            let manifestBytes = try #require(bytes(at: registered.manifestURL))
            let expected = EstateRecord(name: "work", directory: URL(
                fileURLWithPath: data.path + "/databases/a%20b", isDirectory: true))
            #expect(registered.directory.lastPathComponent == "a b")
            #expect(expected.directory.lastPathComponent == "a%20b")
            #expect(!FileManager.default.fileExists(atPath: registered.databaseURL.path))

            let error = try catalogError { try catalog.removeManifest(of: expected) }

            #expect(error == EstateCatalogError.recordMismatch(
                name: expected.name, expectedDirectory: expected.directory, actualDirectory: registered.directory))
            #expect(bytes(at: registered.manifestURL) == manifestBytes)
            #expect(!FileManager.default.fileExists(atPath: registered.databaseURL.path))
            #expect(!FileManager.default.fileExists(atPath: expected.databaseURL.path))
        }
    }

    @Test func remove_manifest_bound_lexical_directory_rules() {
        let cases: [(String, String)] = [
            ("../../a", "../../a"),
            ("./../a", "../a"),
            ("a/../../b", "../b"),
            ("a/../../../b", "../../b"),
            ("../a/..", ".."),
            ("a/./b/../c", "a/c"),
            ("/../a", "/a"),
            ("/../../tmp/work", "/tmp/work"),
            ("/a/b/../../../c", "/c"),
            ("/", "/"),
            ("a/..", ""),
        ]
        for (input, want) in cases {
            #expect(EstateCatalog.lexicalDirectoryPath(input) == want, "lexical case \(input)")
        }
    }
}
