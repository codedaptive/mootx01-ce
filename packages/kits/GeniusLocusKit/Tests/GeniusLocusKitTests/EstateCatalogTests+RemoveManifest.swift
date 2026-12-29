// EstateCatalogTests+RemoveManifest.swift
// EstateCatalogTests: removing an estate's manifest (suite declared in EstateCatalogTests.swift).

import Foundation
import MootProductIdentity
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit

extension EstateCatalogTests {
    /// The database file is absent and an unrelated owned file sits beside the
    /// manifest. The manifest goes; the other file is byte-identical, the rest of
    /// the directory is unchanged, and the estate stays registered.
    @Test func removeManifestDeletesOnlyTheManifestOfAnAbsentDatabase() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let record = try #require(catalog.record(named: "work"))
            try EstateCatalog.writeManifest(sampleManifest("work"), to: record)
            try Data("queue".utf8).write(to: record.queueURL)
            let listing = try FileManager.default.contentsOfDirectory(atPath: record.directory.path).sorted()
            let queueBytes = try Data(contentsOf: record.queueURL)

            try catalog.removeManifest(of: record)

            #expect(!FileManager.default.fileExists(atPath: record.manifestURL.path))
            #expect(try Data(contentsOf: record.queueURL) == queueBytes)
            #expect(try FileManager.default.contentsOfDirectory(atPath: record.directory.path).sorted()
                == listing.filter { $0 != EstateCatalogNames.manifest })
            #expect(try EstateCatalog.load().record(named: "work")?.directory == record.directory)
        }
    }

    /// A database file at the database path means the estate holds data. The
    /// manifest is refused and both files stay exactly as they were.
    @Test func removeManifestRefusesWhenTheDatabaseFileIsPresent() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let record = try #require(catalog.record(named: "work"))
            try EstateCatalog.writeManifest(sampleManifest("work"), to: record)
            let manifestBytes = try Data(contentsOf: record.manifestURL)
            try Data("db".utf8).write(to: record.databaseURL)

            #expect(throws: EstateCatalogError.databaseFilePresent(url: record.databaseURL)) {
                try catalog.removeManifest(of: record)
            }
            #expect(try Data(contentsOf: record.manifestURL) == manifestBytes)
            #expect(try Data(contentsOf: record.databaseURL) == Data("db".utf8))
        }
    }

    /// A directory at the database path counts as present, the same as a file:
    /// the check asks whether anything is there, not whether it is a regular file.
    @Test func removeManifestRefusesWhenTheDatabasePathIsADirectory() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let record = try #require(catalog.record(named: "work"))
            try EstateCatalog.writeManifest(sampleManifest("work"), to: record)
            let manifestBytes = try Data(contentsOf: record.manifestURL)
            try FileManager.default.createDirectory(at: record.databaseURL, withIntermediateDirectories: true)

            #expect(throws: EstateCatalogError.databaseFilePresent(url: record.databaseURL)) {
                try catalog.removeManifest(of: record)
            }
            #expect(try Data(contentsOf: record.manifestURL) == manifestBytes)
            #expect(FileManager.default.fileExists(atPath: record.databaseURL.path))
        }
    }

    /// A dangling symbolic link at the database path counts as present. A check
    /// that follows links finds no file behind the link and would allow the
    /// removal; the link itself has to be what is checked.
    @Test func removeManifestRefusesADanglingSymbolicLinkAtTheDatabasePath() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let record = try #require(catalog.record(named: "work"))
            try EstateCatalog.writeManifest(sampleManifest("work"), to: record)
            let manifestBytes = try Data(contentsOf: record.manifestURL)
            let missing = data.appendingPathComponent("nowhere.sqlite", isDirectory: false)
            try FileManager.default.createSymbolicLink(at: record.databaseURL, withDestinationURL: missing)
            #expect(!FileManager.default.fileExists(atPath: record.databaseURL.path))   // the link's target is absent

            #expect(throws: EstateCatalogError.databaseFilePresent(url: record.databaseURL)) {
                try catalog.removeManifest(of: record)
            }
            #expect(isSymbolicLink(record.databaseURL))
            #expect(try Data(contentsOf: record.manifestURL) == manifestBytes)
        }
    }

    /// A name no registered record carries is refused, even when a manifest for
    /// that name sits in the directory it would have had.
    @Test func removeManifestRefusesANameThatIsNotRegistered() throws {
        try withConfiguration { data in
            let catalog = try EstateCatalog.create()
            let ghost = EstateRecord(name: "ghost", directory: data.appendingPathComponent("databases/ghost", isDirectory: true))
            try EstateCatalog.writeManifest(sampleManifest("ghost"), to: ghost)
            let manifestBytes = try Data(contentsOf: ghost.manifestURL)

            #expect(throws: EstateCatalogError.unknownName("ghost")) {
                try catalog.removeManifest(of: ghost)
            }
            #expect(try Data(contentsOf: ghost.manifestURL) == manifestBytes)
        }
    }

    /// A transient record of the name is at index zero for this invocation, but
    /// it is not registered, so it does not count: its manifest stays in place.
    @Test func removeManifestIgnoresATransientRecordOfTheSameName() throws {
        try withConfiguration { data in
            _ = try EstateCatalog.create()
            let directory = data.appendingPathComponent("elsewhere/scratch7", isDirectory: true)
            try EstateCatalog.writeManifest(sampleManifest("scratch7"),
                                            to: EstateRecord(name: "scratch7", directory: directory))
            let manifestBytes = try Data(contentsOf: directory.appendingPathComponent(EstateCatalogNames.manifest))
            let attached = try EstateCatalog.open(selecting: directory.path)
            #expect(attached.active.kind == .transient && attached.active.name == "scratch7")

            #expect(throws: EstateCatalogError.unknownName("scratch7")) {
                try attached.removeManifest(of: attached.active)
            }
            #expect(try Data(contentsOf: attached.active.manifestURL) == manifestBytes)
        }
    }

    /// A PostgreSQL estate keeps its database at a connection string, so the
    /// files in its directory cannot show whether it holds data. The call
    /// refuses it outright and its manifest stays byte-identical.
    @Test func removeManifestRefusesAPostgreSQLEstateAndLeavesItsManifest() throws {
        try withConfiguration { data in
            let connection = "postgresql://moot@db.example/estates"
            let catalog = try catalogRegistering("pg", in: data, backend: .postgresql(connectionString: connection))
            let record = try #require(catalog.record(named: "pg"))
            #expect(record.backend == .postgresql(connectionString: connection))
            try EstateCatalog.writeManifest(sampleManifest("pg"), to: record)
            let manifestBytes = try Data(contentsOf: record.manifestURL)

            #expect(throws: EstateCatalogError.notSQLiteEstate("pg")) {
                try catalog.removeManifest(of: record)
            }
            #expect(try Data(contentsOf: record.manifestURL) == manifestBytes)
        }
    }

    /// A manifest that is a symbolic link is refused. The link and the file it
    /// points at, which lies outside the estate directory, both stay in place
    /// and the target is byte-identical.
    @Test func removeManifestRefusesASymbolicLinkedManifestAndLeavesItsTarget() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let record = try #require(catalog.record(named: "work"))
            try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
            let outside = data.appendingPathComponent("outside", isDirectory: true)
            try EstateCatalog.writeManifest(sampleManifest("work"), to: EstateRecord(name: "work", directory: outside))
            let target = outside.appendingPathComponent(EstateCatalogNames.manifest, isDirectory: false)
            let targetBytes = try Data(contentsOf: target)
            try FileManager.default.createSymbolicLink(at: record.manifestURL, withDestinationURL: target)

            let error = try catalogError { try catalog.removeManifest(of: record) }
            #expect(isUnreadableManifest(error), "\(String(describing: error))")
            #expect(isSymbolicLink(record.manifestURL))
            #expect(try Data(contentsOf: target) == targetBytes)
        }
    }

    /// An estate directory that is itself a symbolic link is refused, although
    /// the link resolves to a directory holding a valid manifest. The real
    /// directory's manifest is left byte-identical.
    @Test func removeManifestRefusesASymbolicLinkedEstateDirectory() throws {
        try withConfiguration { data in
            let real = data.appendingPathComponent("volumes/work", isDirectory: true)
            try EstateCatalog.writeManifest(sampleManifest("work"), to: EstateRecord(name: "work", directory: real))
            let realManifest = real.appendingPathComponent(EstateCatalogNames.manifest, isDirectory: false)
            let manifestBytes = try Data(contentsOf: realManifest)
            let links = data.appendingPathComponent("links", isDirectory: true)
            try FileManager.default.createDirectory(at: links, withIntermediateDirectories: true)
            let link = links.appendingPathComponent("work", isDirectory: true)
            try FileManager.default.createSymbolicLink(at: link, withDestinationURL: real)
            let catalog = try catalogRegistering("work", at: link, in: data)
            let record = try #require(catalog.record(named: "work"))

            let error = try catalogError { try catalog.removeManifest(of: record) }
            #expect(isUnreadableManifest(error), "\(String(describing: error))")
            #expect(isSymbolicLink(link))
            #expect(try Data(contentsOf: realManifest) == manifestBytes)
        }
    }

    /// With no manifest to remove the call succeeds, and the estate directory's
    /// contents are the same afterwards.
    @Test func removeManifestSucceedsWhenTheManifestIsAlreadyAbsent() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let record = try #require(catalog.record(named: "work"))
            try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
            try Data("queue".utf8).write(to: record.queueURL)
            let listing = try FileManager.default.contentsOfDirectory(atPath: record.directory.path).sorted()
            #expect(listing == [EstateCatalogNames.queue])

            try catalog.removeManifest(of: record)

            #expect(try FileManager.default.contentsOfDirectory(atPath: record.directory.path).sorted() == listing)
        }
    }

    /// With no estate directory the call succeeds and creates nothing: the
    /// directory is still absent afterwards, and no manifest is written into it.
    @Test func removeManifestSucceedsWithoutCreatingAMissingEstateDirectory() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let record = try #require(catalog.record(named: "work"))
            #expect(!FileManager.default.fileExists(atPath: record.directory.path))

            try catalog.removeManifest(of: record)

            #expect(!FileManager.default.fileExists(atPath: record.directory.path))
        }
    }

    /// A manifest path that is a directory is refused and left as it was. A
    /// marker file inside it still exists afterwards, so the directory was not
    /// deleted along with the refusal.
    @Test func removeManifestRefusesAManifestPathThatIsADirectory() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let record = try #require(catalog.record(named: "work"))
            try FileManager.default.createDirectory(at: record.manifestURL, withIntermediateDirectories: true)
            let marker = record.manifestURL.appendingPathComponent("marker", isDirectory: false)
            try Data("keep".utf8).write(to: marker)

            let error = try catalogError { try catalog.removeManifest(of: record) }
            #expect(isUnreadableManifest(error), "\(String(describing: error))")
            #expect(try Data(contentsOf: marker) == Data("keep".utf8))
        }
    }

    /// A database path whose lstat fails for a reason other than "no such
    /// file" proves neither presence nor absence, so the call refuses. Here the
    /// estate directory path is a regular file, so the lstat fails with "not a
    /// directory"; the file is byte-identical afterwards.
    @Test func removeManifestRefusesWhenTheDatabasePathCannotBeChecked() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let record = try #require(catalog.record(named: "work"))
            try FileManager.default.createDirectory(at: record.directory.deletingLastPathComponent(),
                                                    withIntermediateDirectories: true)
            try Data("not a directory".utf8).write(to: record.directory)

            let error = try catalogError { try catalog.removeManifest(of: record) }
            #expect(isUnreadableManifest(error), "\(String(describing: error))")
            #expect(try Data(contentsOf: record.directory) == Data("not a directory".utf8))
        }
    }
}
