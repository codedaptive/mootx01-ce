// DbDeleteAuthenticationTests+IdentityKeyDisposal.swift
//
// The db delete authentication suite's identity-key disposal (ruling R-217 items
// 4-6): its order, a failed disposal and its rerun, and a missing key.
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
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

extension DrainClosesEstateTests.DbDeleteAuthenticationTests {
    /// Ruling R-217 items 4-5, twinned in Rust under the same name. The identity
    /// key is disposed of after the UUID is read and before any removal, so the
    /// first event is the identity disposal and the db key comes last.
    @Test("the Keychain identity key is disposed of after the estate UUID is read and before anything is removed, and the db key comes last")
    func deleteDisposesIdentityKeyBeforeAnyRemoval() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let entries = Self.entryNames(scratch.victim.directory)
        var events: [String] = []
        var lines: [String] = []

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        try await DbDeleteCommand.performDelete(
            name: "victim", yes: true, authority: StubAuthority(.allow),
            confirm: { _ in false },
            disposeKey: { _ in events.append("dbkey"); return [] },
            readEstateID: { _ in events.append("read"); return Self.estateID },
            disposeIdentityKey: { events.append("identity:\($0.uuidString)") },
            catalog: &scratch.catalog,
            report: { lines.append($0) },
            removeEntry: { entry in
                events.append("entry")
                try FileManager.default.removeItem(at: entry)
            })

        let identity = "identity:\(Self.estateID.uuidString)"
        #expect(events == ["read", identity] + entries.map { _ in "entry" } + ["dbkey"],
                "the UUID is read, then the identity key is disposed of, then the entries go, then the db key comes last")
        #expect(lines == ["Estate 'victim' deleted."])
        #expect(!FileManager.default.fileExists(atPath: scratch.victim.directory.path))
        #expect(scratch.catalog.record(named: "victim") == nil)
        #expect(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") == nil)
    }

    /// Ruling R-217 item 5, twinned in Rust under the same name. A failed identity
    /// disposal fails the delete with the § 5.14 Keychain line and removes nothing.
    @Test("a failed Keychain identity-key disposal fails the delete with nothing removed, and keeps the record and the directory")
    func deleteIdentityKeyDisposalErrorKeepsEverything() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let record = scratch.victim
        let entries = Self.entryNames(record.directory)
        var removals = 0
        var keyDisposals = 0
        var thrown: Error?

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        do {
            try await DbDeleteCommand.performDelete(
                name: "victim", yes: true, authority: StubAuthority(.allow),
                confirm: { _ in false },
                disposeKey: { _ in keyDisposals += 1; return [] },
                readEstateID: { _ in Self.estateID },
                disposeIdentityKey: { _ in throw IdentityStubError.refused },
                catalog: &scratch.catalog,
                removeEntry: { entry in
                    removals += 1
                    try FileManager.default.removeItem(at: entry)
                })
        } catch {
            thrown = error
        }

        let refusal = IdentityStubError.refused
        let expected = "could not remove Keychain key for estate 'victim': \(String(describing: refusal)). The catalog record is kept; rerun `mootx01 db delete victim` to finish the removal."
        let failure = try #require(thrown as? DbFailure)
        #expect(failure.reason == expected)
        #expect(failure.description == expected)
        #expect(removals == 0, "no entry is removed before the identity key is disposed of")
        #expect(keyDisposals == 0, "the db key is not disposed of after a failed identity disposal")
        #expect(Self.entryNames(record.directory) == entries, "the directory's entries are intact")
        #expect(FileManager.default.fileExists(atPath: record.directory.path))
        #expect(scratch.catalog.record(named: "victim") == record)
        try #require(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") == record)
        #expect(try String(contentsOf: record.databaseURL, encoding: .utf8) == "estate-bytes")
    }

    /// Ruling R-217 item 5, twinned in Rust under the same name. A Keychain item
    /// that is already absent is success, so the delete finishes; a key that is
    /// stored is removed by the same call.
    @Test("a Keychain identity key that is missing is not an error, and a stored one is removed")
    func deleteTreatsMissingIdentityKeyAsNoError() async throws {
        do {
            var scratch = try Scratch()
            defer { scratch.tearDown() }
            let store = InMemoryEstateIdentityKeyStore()
            var lines: [String] = []

            try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
            try await DbDeleteCommand.performDelete(
                name: "victim", yes: true, authority: StubAuthority(.allow),
                confirm: { _ in false }, disposeKey: { _ in [] },
                readEstateID: { _ in Self.estateID },
                disposeIdentityKey: { try GeniusLocusKit.disposeEstateIdentityKey(forEstateID: $0, store: store) },
                catalog: &scratch.catalog,
                report: { lines.append($0) })

            #expect(lines == ["Estate 'victim' deleted."], "a missing identity key finishes the delete")
            #expect(scratch.catalog.record(named: "victim") == nil)
        }
        do {
            var scratch = try Scratch()
            defer { scratch.tearDown() }
            let store = InMemoryEstateIdentityKeyStore()
            try store.storePrivateKey(Data(repeating: 7, count: 32), forEstateID: Self.estateID)
            var lines: [String] = []

            try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
            try await DbDeleteCommand.performDelete(
                name: "victim", yes: true, authority: StubAuthority(.allow),
                confirm: { _ in false }, disposeKey: { _ in [] },
                readEstateID: { _ in Self.estateID },
                disposeIdentityKey: { try GeniusLocusKit.disposeEstateIdentityKey(forEstateID: $0, store: store) },
                catalog: &scratch.catalog,
                report: { lines.append($0) })

            #expect(lines == ["Estate 'victim' deleted."])
            #expect(store._storedPrivateKey(forEstateID: Self.estateID) == nil, "the stored identity key is removed")
        }
    }

    /// Ruling R-217 items 5-6, twinned in Rust under the same name. After a failed
    /// identity disposal the first run removes nothing; an authenticated rerun
    /// disposes of the same identity key, finishes the removal and prints the
    /// ordinary success line.
    @Test("a rerun after a failed identity-key disposal finishes: the first run removes nothing, the second prints the success line")
    func deleteRerunAfterIdentityDisposalFailureFinishes() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let authority = StubAuthority(.allow)
        let record = scratch.victim
        let entries = Self.entryNames(record.directory)
        var identityCalls: [UUID] = []
        var keyDisposals = 0
        let disposeIdentityKey: (UUID) throws -> Void = { id in
            identityCalls.append(id)
            if identityCalls.count == 1 { throw IdentityStubError.refused }
        }

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        var firstFailure: Error?
        do {
            try await DbDeleteCommand.performDelete(
                name: "victim", yes: true, authority: authority,
                confirm: { _ in false }, disposeKey: { _ in keyDisposals += 1; return [] },
                readEstateID: { _ in Self.estateID },
                disposeIdentityKey: disposeIdentityKey,
                catalog: &scratch.catalog)
        } catch {
            firstFailure = error
        }

        let refusal = IdentityStubError.refused
        let expected = "could not remove Keychain key for estate 'victim': \(String(describing: refusal)). The catalog record is kept; rerun `mootx01 db delete victim` to finish the removal."
        let failure = try #require(firstFailure as? DbFailure)
        #expect(failure.reason == expected)
        #expect(keyDisposals == 0)
        #expect(Self.entryNames(record.directory) == entries, "the first run removed nothing")
        #expect(FileManager.default.fileExists(atPath: record.directory.path))
        try #require(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") == record, "the record survives the failed run")

        // A fresh command loads the retained record, and the rerun authenticates again.
        scratch.catalog = try persisted()
        var rerunLines: [String] = []
        try await DbDeleteCommand.performDelete(
            name: "victim", yes: true, authority: authority,
            confirm: { _ in false }, disposeKey: { _ in keyDisposals += 1; return [] },
            readEstateID: { _ in Self.estateID },
            disposeIdentityKey: disposeIdentityKey,
            catalog: &scratch.catalog,
            report: { rerunLines.append($0) })

        #expect(rerunLines == ["Estate 'victim' deleted."])
        #expect(identityCalls == [Self.estateID, Self.estateID], "each run disposes of the identity key once, for the same UUID")
        #expect(keyDisposals == 1, "the db key is disposed of once, by the run that finishes")
        #expect(authority.requestedTiers == [.secret, .secret], "a retry authenticates again")
        #expect(!FileManager.default.fileExists(atPath: record.directory.path))
        #expect(scratch.catalog.record(named: "victim") == nil)
        #expect(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") == nil)
    }
}
#endif
