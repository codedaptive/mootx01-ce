// EstateCatalogTests+RemoveManifestBound.swift
// EstateCatalogTests: removing only the inspected record's manifest: record, backend and directory bindings (suite declared in EstateCatalogTests.swift).

import Foundation
import MootProductIdentity
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit

extension EstateCatalogTests {
    /// The caller inspected `work` at A and holds that record. A separate catalog
    /// instance relocates `work` to B; a reload gives the receiver B's record.
    /// Presenting the inspected record refuses with a mismatch; both manifests,
    /// both notes files and the catalog keep their bytes.
    @Test func remove_manifest_bound_relocated_record() throws {
        try withConfiguration { data in
            let (inspected, second) = try inspectedAndSecondDirectory(in: data)
            var relocator = try EstateCatalog.load()
            try relocator.relocate(name: "work", to: second)
            let receiver = try EstateCatalog.load()
            let registered = try #require(receiver.record(named: "work"))
            #expect(registered.directory == second)
            let secondManifest = second.appendingPathComponent(EstateCatalogNames.manifest, isDirectory: false)
            let secondBytes = try #require(bytes(at: secondManifest))
            let watched = [inspected.manifestURL, secondManifest, EstateCatalog.catalogURL,
                           inspected.directory.appendingPathComponent("notes.txt", isDirectory: false),
                           second.appendingPathComponent("notes.txt", isDirectory: false)]
            let before = bytes(at: watched)
            #expect(before.allSatisfy { $0 != nil }, "the fixture holds every watched file")

            let error = try catalogError { try receiver.removeManifest(of: inspected) }

            #expect(bytes(at: secondManifest) == secondBytes, "B's manifest was removed or changed")
            #expect(bytes(at: watched) == before, "a watched file changed")
            #expect(error == EstateCatalogError.recordMismatch(
                name: inspected.name, expectedDirectory: inspected.directory,
                actualDirectory: registered.directory))
        }
    }

    /// The caller inspected `work` at A. A separate catalog instance removes
    /// `work` and registers the name again at B; the caller reloads. Presenting A's
    /// record refuses with a mismatch; both manifests, both notes files and the
    /// catalog keep their bytes.
    @Test func remove_manifest_bound_reregistered_name() throws {
        try withConfiguration { data in
            let (inspected, second) = try inspectedAndSecondDirectory(in: data)
            var registrar = try EstateCatalog.load()
            try registrar.remove(name: "work")
            try registrar.register(name: "work", directory: second)
            let receiver = try EstateCatalog.load()
            let registered = try #require(receiver.record(named: "work"))
            #expect(registered.directory == second)
            let secondManifest = second.appendingPathComponent(EstateCatalogNames.manifest, isDirectory: false)
            let secondBytes = try #require(bytes(at: secondManifest))
            let watched = [inspected.manifestURL, secondManifest, EstateCatalog.catalogURL,
                           inspected.directory.appendingPathComponent("notes.txt", isDirectory: false),
                           second.appendingPathComponent("notes.txt", isDirectory: false)]
            let before = bytes(at: watched)
            #expect(before.allSatisfy { $0 != nil }, "the fixture holds every watched file")

            let error = try catalogError { try receiver.removeManifest(of: inspected) }

            #expect(bytes(at: secondManifest) == secondBytes, "B's manifest was removed or changed")
            #expect(bytes(at: watched) == before, "a watched file changed")
            #expect(error == EstateCatalogError.recordMismatch(
                name: inspected.name, expectedDirectory: inspected.directory,
                actualDirectory: registered.directory))
        }
    }

    /// The expected record is `work` at the registered directory, but transient:
    /// one invocation's record, never the registered one. The name matches the
    /// registered `work`, so the kind must refuse, and A's manifest stays.
    @Test func remove_manifest_bound_transient_expected() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let inspected = try #require(catalog.record(named: "work"))
            try EstateCatalog.writeManifest(sampleManifest("work"), to: inspected)
            let manifestBytes = try #require(bytes(at: inspected.manifestURL))
            let transient = EstateRecord(name: "work", directory: inspected.directory, kind: .transient)

            let error = try catalogError { try catalog.removeManifest(of: transient) }

            #expect(bytes(at: inspected.manifestURL) == manifestBytes, "the registered record's manifest was removed or changed")
            #expect(error == EstateCatalogError.recordMismatch(
                name: transient.name, expectedDirectory: transient.directory,
                actualDirectory: inspected.directory))
        }
    }

    /// The expected record names a PostgreSQL backend at the directory the SQLite
    /// `work` occupies. The backends differ, so the call refuses, and the SQLite
    /// record's manifest stays.
    @Test func remove_manifest_bound_backend_mismatch() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let inspected = try #require(catalog.record(named: "work"))
            try EstateCatalog.writeManifest(sampleManifest("work"), to: inspected)
            let manifestBytes = try #require(bytes(at: inspected.manifestURL))
            let expected = EstateRecord(name: "work", directory: inspected.directory,
                                        backend: .postgresql(connectionString: "postgresql://moot@db.example/estates"))

            let error = try catalogError { try catalog.removeManifest(of: expected) }

            #expect(bytes(at: inspected.manifestURL) == manifestBytes, "the SQLite record's manifest was removed or changed")
            #expect(error == EstateCatalogError.recordMismatch(
                name: expected.name, expectedDirectory: expected.directory,
                actualDirectory: inspected.directory))
        }
    }

    /// Both records are PostgreSQL at the same directory, with different
    /// connection strings. Full backend equality fails, so the mismatch refuses.
    /// The PostgreSQL gate applies only to a matching record and must not answer,
    /// and the refusal names no connection string, password included.
    @Test func remove_manifest_bound_postgresql_connection_mismatch() throws {
        try withConfiguration { data in
            let stored = "postgresql://moot:s3cret-pass@db.example/estates"
            let presented = "postgresql://moot:s3cret-pass@db.example/other"
            let catalog = try catalogRegistering("work", in: data, backend: .postgresql(connectionString: stored))
            let inspected = try #require(catalog.record(named: "work"))
            try EstateCatalog.writeManifest(sampleManifest("work"), to: inspected)
            let manifestBytes = try #require(bytes(at: inspected.manifestURL))
            let expected = EstateRecord(name: "work", directory: inspected.directory,
                                        backend: .postgresql(connectionString: presented))

            let error = try catalogError { try catalog.removeManifest(of: expected) }

            #expect(bytes(at: inspected.manifestURL) == manifestBytes, "the PostgreSQL manifest was removed or changed")
            #expect(error == EstateCatalogError.recordMismatch(
                name: expected.name, expectedDirectory: expected.directory,
                actualDirectory: inspected.directory))
            #expect(error?.description == "estate 'work' does not match the inspected record (expected directory: \(expected.directory.path), registered directory: \(inspected.directory.path)); the manifest is kept")
            #expect(!String(describing: error).contains(stored), "the refusal carries the registered connection string")
            #expect(!String(describing: error).contains(presented), "the refusal carries the presented connection string")
            #expect(!String(describing: error).contains("s3cret-pass"), "the refusal carries the connection secret")
        }
    }

    /// `work` is registered at a directory that exists and holds an unrelated
    /// file but no manifest, and the expected record names another directory.
    /// An absent manifest is success only for the record the caller holds, so the
    /// mismatch must refuse, and the directory it names is not created.
    @Test func remove_manifest_bound_absent_manifest() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let inspected = try #require(catalog.record(named: "work"))
            try FileManager.default.createDirectory(at: inspected.directory, withIntermediateDirectories: true)
            let notes = inspected.directory.appendingPathComponent("notes.txt", isDirectory: false)
            try Data("notes".utf8).write(to: notes)
            let expected = EstateRecord(name: "work", directory: data.appendingPathComponent("elsewhere/work-c", isDirectory: true))
            #expect(!FileManager.default.fileExists(atPath: inspected.manifestURL.path), "fixture: no manifest")

            let error = try catalogError { try catalog.removeManifest(of: expected) }

            #expect(error == EstateCatalogError.recordMismatch(
                name: expected.name, expectedDirectory: expected.directory,
                actualDirectory: inspected.directory))
            #expect(bytes(at: notes) == Data("notes".utf8), "the notes file changed")
            #expect(!FileManager.default.fileExists(atPath: expected.directory.path), "the named directory was created")
        }
    }

    /// The registered directory of `work` does not exist, and the expected record
    /// names another directory. The mismatch must refuse before the missing
    /// manifest counts as success, and neither directory is created.
    @Test func remove_manifest_bound_missing_directory() throws {
        try withConfiguration { data in
            let catalog = try catalogRegistering("work", in: data)
            let inspected = try #require(catalog.record(named: "work"))
            let expected = EstateRecord(name: "work", directory: data.appendingPathComponent("elsewhere/work-c", isDirectory: true))
            #expect(!FileManager.default.fileExists(atPath: inspected.directory.path), "fixture: no directory")

            let error = try catalogError { try catalog.removeManifest(of: expected) }

            #expect(error == EstateCatalogError.recordMismatch(
                name: expected.name, expectedDirectory: expected.directory,
                actualDirectory: inspected.directory))
            #expect(!FileManager.default.fileExists(atPath: inspected.directory.path), "the registered directory was created")
            #expect(!FileManager.default.fileExists(atPath: expected.directory.path), "the named directory was created")
        }
    }
}
