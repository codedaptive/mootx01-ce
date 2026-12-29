// DbDeleteAuthenticationTests+IdentityRead.swift
//
// The db delete authentication suite's estate-identity read (ruling R-217 items
// 4 and 6): an unreadable UUID warns, a failed warning refuses, and the production
// reader never reaches the identity-key store.
// One behaviour's tests, kept whole: the small-files test rule allows up to 300 lines.

#if os(macOS)
import ArgumentParser
import AriaMCP
import Darwin
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import LocusKit
import MootInstallerCore
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

extension DrainClosesEstateTests.DbDeleteAuthenticationTests {
    /// Ruling R-217 item 6, twinned in Rust under the same name. An unreadable UUID
    /// warns with the exact line on stderr, disposes of no identity key, and the
    /// delete still ends with the success line.
    @Test("an unreadable estate identity warns with the exact line, disposes of no identity key, and the delete still finishes")
    func deleteWithUnreadableIdentityWarnsAndFinishes() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let directory = scratch.victim.directory
        var identityDisposals = 0
        var warnings: [String] = []
        var lines: [String] = []

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        try await DbDeleteCommand.performDelete(
            name: "victim", yes: true, authority: StubAuthority(.allow),
            confirm: { _ in false }, disposeKey: { _ in [] },
            readEstateID: { _ in throw UnreadableStub.unreadable },
            disposeIdentityKey: { _ in identityDisposals += 1 },
            catalog: &scratch.catalog,
            report: { lines.append($0) },
            warn: { warnings.append($0) })

        let unreadable = UnreadableStub.unreadable
        #expect(warnings == ["warning: could not read the identity of estate 'victim': \(String(describing: unreadable)); its signing key, if it has one, is left in the Keychain"])
        #expect(identityDisposals == 0, "without the UUID no identity key is named, so none is disposed of")
        #expect(lines == ["Estate 'victim' deleted."])
        #expect(!FileManager.default.fileExists(atPath: directory.path))
        #expect(scratch.catalog.record(named: "victim") == nil)
        try #require(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") == nil)
    }

    @Test("a failed unreadable-identity warning refuses the delete before any removal or key disposal")
    func deleteRefusesWhenTheIdentityWarningCannotBeWritten() async throws {
        enum WarningStub: Error, CustomStringConvertible {
            case refused
            var description: String { "stub warning write refusal" }
        }
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let record = scratch.victim
        let entries = Self.entryNames(record.directory)
        let originalFiles = try entries.map { try Data(contentsOf: record.directory.appendingPathComponent($0)) }
        let writeFailure = WarningStub.refused
        var removals = 0
        var keyDisposals = 0
        var identityDisposals = 0
        var warnings: [String] = []
        var lines: [String] = []
        var thrown: Error?

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        do {
            try await DbDeleteCommand.performDelete(
                name: "victim", yes: true, authority: StubAuthority(.allow),
                confirm: { _ in false },
                disposeKey: { _ in keyDisposals += 1; return [] },
                readEstateID: { _ in throw UnreadableStub.unreadable },
                disposeIdentityKey: { _ in identityDisposals += 1 },
                catalog: &scratch.catalog,
                report: { lines.append($0) },
                warn: { warnings.append($0); throw writeFailure },
                removeEntry: { entry in
                    removals += 1
                    try FileManager.default.removeItem(at: entry)
                })
        } catch {
            thrown = error
        }

        #expect(removals == 0, "no entry is removed when the warning cannot be written")
        #expect(keyDisposals == 0, "the db key is not disposed of when the warning cannot be written")
        #expect(identityDisposals == 0, "an unreadable UUID never names an identity key")
        #expect(lines.isEmpty, "the refusal prints no success line")
        #expect(warnings == ["warning: could not read the identity of estate 'victim': \(String(describing: UnreadableStub.unreadable)); its signing key, if it has one, is left in the Keychain"])
        #expect(Self.entryNames(record.directory) == entries, "the directory's entries are intact")
        #expect(FileManager.default.fileExists(atPath: record.directory.path))
        #expect(scratch.catalog.record(named: "victim") == record)
        try #require(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") == record)
        let expected = "could not report that the identity of estate 'victim' could not be read: \(String(describing: writeFailure))"
        let failure = try #require(thrown as? DbFailure)
        #expect(failure.reason == expected)
        #expect(failure.description == expected)
        let remainingFiles = try entries.map { try Data(contentsOf: record.directory.appendingPathComponent($0)) }
        #expect(remainingFiles == originalFiles, "every estate file keeps its original bytes")
    }
    /// Ruling R-217 item 4, twinned in Rust under the same name. The production
    /// reader returns a real estate's UUID without any contact with the identity-key
    /// store, so it mints no key. On a directory with no database it throws and
    /// creates no file.
    ///
    /// Why this test can pass 5 seconds (7.2 s measured in a suite run): it is the
    /// only test in this suite that opens a real GeniusLocusKit estate, so it pays
    /// the process's one-time FDC bundle build, `EideticLib.warm()`, which
    /// `EstateCoordinator.open` awaits before admitting the first estate. Measured
    /// alone on 2026-10-24: the first provision 1.69 s (that build included), a
    /// second provision 0.25 s, the read 0.007 s, the test 1.95 s. The build is
    /// CPU-bound, so its time grows with machine load. The estate open awaits
    /// its readiness; there is no fixed sleep. The test uses a real estate,
    /// and the reader opens it through the same
    /// `EstateCoordinator.open`.
    // slow: end-to-end product validation (live estate, FDC build)
    @Test("reading the estate UUID never reaches the identity-key store, and a directory with no database is refused without creating a file")
    func deleteIdentityReadMintsNoKey() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        let realDirectory = scratch.root.appendingPathComponent("estates/real", isDirectory: true)
        try scratch.catalog.register(name: "real", directory: realDirectory)
        let real = try #require(scratch.catalog.record(named: "real"))
        let provisioned = try await Self.provisionPlaintextEstate(real)
        let store = TouchRecordingIdentityKeyStore()

        let read = try await DbDeleteCommand.readEstateID(of: real, identityKeyStore: store, now: testNow)
        #expect(read == provisioned, "the reader returns the estate's own UUID")
        #expect(store.calls.isEmpty, "the read makes no call to the identity-key store, so it mints no key")

        let bareDirectory = scratch.root.appendingPathComponent("estates/bare", isDirectory: true)
        try FileManager.default.createDirectory(at: bareDirectory, withIntermediateDirectories: true)
        let bare = EstateRecord(name: "bare", directory: bareDirectory)
        try EstateCatalog.writeManifest(EstateManifest(name: "bare", schemaVersion: GeniusLocusKitSchema.version,
            formatVersion: .current, encryption: .plaintext, created: "2026-10-14T00:00:00Z"), to: bare)
        let bareEntries = Self.entryNames(bareDirectory)
        let bareStore = TouchRecordingIdentityKeyStore()
        var thrown: Error?
        do {
            _ = try await DbDeleteCommand.readEstateID(of: bare, identityKeyStore: bareStore, now: testNow)
        } catch {
            thrown = error
        }

        #expect(thrown != nil, "a directory with no database has no UUID to read")
        #expect(Self.entryNames(bareDirectory) == bareEntries, "the read creates no file in the directory")
        #expect(!FileManager.default.fileExists(atPath: bare.databaseURL.path))
        #expect(bareStore.calls.isEmpty, "a failed read also never reaches the identity-key store")
    }
}
#endif
