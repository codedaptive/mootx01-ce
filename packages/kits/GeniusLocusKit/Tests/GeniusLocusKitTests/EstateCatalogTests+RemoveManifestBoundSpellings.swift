// EstateCatalogTests+RemoveManifestBoundSpellings.swift
// EstateCatalogTests: removing only the inspected record's manifest: case variants, symbolic-link aliases, the receiver snapshot and Unicode spellings (suite declared in EstateCatalogTests.swift).

import Foundation
import MootProductIdentity
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit

extension EstateCatalogTests {
    /// The expected directory is the registered one with its last component in
    /// another letter case. On a case-insensitive volume it names the same
    /// directory. The comparison is exact, so no case folding widens the match,
    /// and the manifest must stay.
    @Test func remove_manifest_bound_case_variant_refused() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let inspected = try #require(catalog.record(named: "work"))
            try EstateCatalog.writeManifest(sampleManifest("work"), to: inspected)
            let manifestBytes = try #require(bytes(at: inspected.manifestURL))
            let expected = EstateRecord(name: "work", directory: data.appendingPathComponent("databases/WORK", isDirectory: true))

            let error = try catalogError { try catalog.removeManifest(of: expected) }

            #expect(bytes(at: inspected.manifestURL) == manifestBytes, "the manifest was removed or changed")
            #expect(error == EstateCatalogError.recordMismatch(
                name: expected.name, expectedDirectory: expected.directory,
                actualDirectory: inspected.directory))
        }
    }

    /// The expected directory is a symbolic link to the registered one. The
    /// comparison is lexical and does not follow links, so the alias must refuse
    /// even though it reaches the same files, and the manifest it reaches stays.
    @Test func remove_manifest_bound_symlink_alias_refused() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let inspected = try #require(catalog.record(named: "work"))
            try EstateCatalog.writeManifest(sampleManifest("work"), to: inspected)
            let manifestBytes = try #require(bytes(at: inspected.manifestURL))
            let links = data.appendingPathComponent("links", isDirectory: true)
            try FileManager.default.createDirectory(at: links, withIntermediateDirectories: true)
            let alias = links.appendingPathComponent("work", isDirectory: true)
            try FileManager.default.createSymbolicLink(at: alias, withDestinationURL: inspected.directory)
            let expected = EstateRecord(name: "work", directory: alias)

            let error = try catalogError { try catalog.removeManifest(of: expected) }

            #expect(isSymbolicLink(alias), "fixture: the alias is a symbolic link")
            #expect(bytes(at: inspected.manifestURL) == manifestBytes, "the manifest reached through the alias was removed or changed")
            #expect(error == EstateCatalogError.recordMismatch(
                name: expected.name, expectedDirectory: expected.directory,
                actualDirectory: inspected.directory))
        }
    }

    /// The receiver is a catalog loaded before the relocation, so it still holds
    /// A, and another loader moves `work` to B on disk. The call removes the
    /// manifest of the record the receiver holds, A, and B is left alone. This
    /// pins a limitation: the receiver's own record is what the call acts on.
    @Test func remove_manifest_bound_receiver_snapshot() throws {
        try withConfiguration { data in
            let (inspected, second) = try inspectedAndSecondDirectory(in: data)
            let snapshot = try EstateCatalog.load()
            var relocator = try EstateCatalog.load()
            try relocator.relocate(name: "work", to: second)
            let secondManifest = second.appendingPathComponent(EstateCatalogNames.manifest, isDirectory: false)
            let secondBytes = try #require(bytes(at: secondManifest))

            try snapshot.removeManifest(of: inspected)

            #expect(!FileManager.default.fileExists(atPath: inspected.manifestURL.path),
                    "the snapshot's own record, A, is the one acted on")
            #expect(bytes(at: secondManifest) == secondBytes, "B's manifest changed")
        }
    }

    /// The actual directory is registered and holds a manifest and a sentinel
    /// file. The expected record is decoded, not initialised, from a raw
    /// percent-encoded spelling of the opposite canonical form of the actual
    /// directory's observed path. Swift `String` equality reads the two paths as
    /// one, while their normalised UTF-8 differs, so the removal must compare the
    /// bytes and refuse as a mismatch. The manifest, the sentinel file and the
    /// catalog keep their bytes.
    @Test func remove_manifest_bound_unicode_directory_mismatch() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", at: URL(fileURLWithPath: data.path + "/databases/caf\u{E9}", isDirectory: true), in: data)
            let inspected = try #require(catalog.record(named: "work"))
            try EstateCatalog.writeManifest(sampleManifest("work"), to: inspected)
            let sentinel = inspected.directory.appendingPathComponent("notes.txt", isDirectory: false)
            try Data("notes".utf8).write(to: sentinel)
            let actual = inspected.directory.standardized.path
            let spelled = "/../" + oppositeSpelling(of: actual).dropFirst()
            let encoded = try #require(spelled.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed))
            let expected = try JSONDecoder().decode(EstateRecord.self, from: Data("""
                {"name":"work","directory":"file://\(encoded)","kind":"registered","backend":{"kind":"sqlite"}}
                """.utf8))
            try #require(expected.directory.path.hasPrefix("/../"), "fixture: the expected spelling retains its parent component")
            let expectedPath = String(expected.directory.path.dropFirst(3))
            let spellings = "actual \(utf8Hex(actual)); expected \(utf8Hex(expectedPath)); raw \(expected.directory.absoluteString)"
            try #require(expected.directory.absoluteString == "file://\(encoded)",
                         "fixture: the raw spelling is kept; \(spellings)")
            try #require(!expectedPath.utf8.elementsEqual(actual.utf8),
                         "fixture: the normalised UTF-8 differs; \(spellings)")
            try #require(expectedPath == actual, "fixture: String equality holds; \(spellings)")
            let watched = [inspected.manifestURL, sentinel, EstateCatalog.catalogURL]
            let before = bytes(at: watched)
            #expect(before.allSatisfy { $0 != nil }, "the fixture holds every watched file")

            let error = try catalogError { try catalog.removeManifest(of: expected) }

            #expect(bytes(at: watched) == before, "a watched file changed; \(spellings)")
            let refusal = try #require(mismatchPaths(error), "\(String(describing: error))")
            #expect(refusal.name == "work")
            #expect(refusal.expected == Array(expected.directory.path.utf8))
            #expect(refusal.actual == Array(inspected.directory.path.utf8))
        }
    }

    /// Both records are PostgreSQL at one directory. Their connection strings
    /// differ in one letter of the password: ASCII K in the registered string,
    /// U+212A KELVIN SIGN in the presented one. Swift `String` equality reads the
    /// two strings as one, so the comparison must be on their bytes; the presented
    /// record refuses as a mismatch. The manifest, the sentinel file and the
    /// catalog keep their bytes, and the refusal carries neither connection
    /// string nor the password.
    @Test func remove_manifest_bound_unicode_postgresql_mismatch() throws {
        try withConfiguration { data in
            let secret = "ey-7f3a-test-only"
            let stored = "postgresql://moot:K\(secret)@db.example/estates"
            let presented = "postgresql://moot:\u{212A}\(secret)@db.example/estates"
            let catalog = try catalogRegistering("work", in: data, backend: .postgresql(connectionString: stored))
            let inspected = try #require(catalog.record(named: "work"))
            try EstateCatalog.writeManifest(sampleManifest("work"), to: inspected)
            let sentinel = inspected.directory.appendingPathComponent("notes.txt", isDirectory: false)
            try Data("notes".utf8).write(to: sentinel)
            let expected = EstateRecord(name: "work", directory: inspected.directory,
                                        backend: .postgresql(connectionString: presented))
            let watched = [inspected.manifestURL, sentinel, EstateCatalog.catalogURL]
            let before = bytes(at: watched)
            #expect(before.allSatisfy { $0 != nil }, "the fixture holds every watched file")
            #expect(!presented.utf8.elementsEqual(stored.utf8), "fixture: the connection strings differ in their UTF-8 bytes")
            #expect(presented == stored, "fixture: Swift String equality reads the two connection strings as one")

            let error = try catalogError { try catalog.removeManifest(of: expected) }

            #expect(bytes(at: watched) == before, "a watched file changed")
            let refusal = try #require(mismatchPaths(error), "\(String(describing: error))")
            #expect(refusal.name == "work")
            #expect(refusal.expected == Array(expected.directory.path.utf8))
            #expect(refusal.actual == Array(inspected.directory.path.utf8))
            let description = try #require(error).description
            for hidden in [stored, presented, secret] {
                #expect(!containsBytes(description, hidden), "the refusal carries a connection string or the password")
            }
        }
    }
}
