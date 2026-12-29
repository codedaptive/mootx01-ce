// DbDeleteAuthenticationTests+Removal.swift
//
// The db delete authentication suite's removal tests: late entries and entry
// symlinks, a db-key removal failure and its rerun, and an unlistable key directory.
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
    /// Twin of the Rust
    /// `commands::db::tests::delete_of_a_file_landing_after_the_listing_keeps_the_key_and_record`.
    @Test("an entry landing after the removal listing keeps the key, the record and the new files")
    func deleteOfAFileLandingAfterTheListingKeepsTheKeyAndRecord() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let record = scratch.victim
        let planted = ["b-late", "a-late"].map { record.directory.appendingPathComponent($0) }
        let bytes = Data("late encrypted bytes".utf8)
        var entriesRemaining = try FileManager.default.contentsOfDirectory(atPath: record.directory.path).count
        var disposalCalls = 0
        var thrown: Error?

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        do {
            try await DbDeleteCommand.performDelete(
                name: "victim", yes: true, authority: StubAuthority(.allow),
                confirm: { _ in false },
                disposeKey: { _ in disposalCalls += 1; return [] }, readEstateID: { _ in Self.estateID }, disposeIdentityKey: { _ in },
                catalog: &scratch.catalog,
                removeEntry: { entry in
                    entriesRemaining -= 1
                    if entriesRemaining == 0 {
                        for file in planted { try bytes.write(to: file) }
                    }
                    try FileManager.default.removeItem(at: entry)
                })
        } catch { thrown = error }

        #expect(entriesRemaining == 0, "the files land while the last listed entry is being removed")
        #expect(disposalCalls == 0, "a late entry must keep its encryption key")
        #expect(scratch.catalog.record(named: "victim") == record)
        try #require(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") == record)
        #expect(FileManager.default.fileExists(atPath: record.directory.path))
        for file in planted { #expect(try Data(contentsOf: file) == bytes) }
        let failure = try #require(thrown as? DbFailure)
        #expect(failure.description == "cannot delete estate 'victim': the estate's files are removed, but its key could not be removed: install key at \(record.databaseURL.path) was not removed: its directory still holds a-late. Nothing was changed. Remove the estate's files first, then remove the key.")
    }

    /// Twin of the Rust
    /// `commands::db::tests::delete_unlinks_a_symlink_among_the_estate_entries_without_following_it`.
    @Test("delete unlinks an estate entry's symlink without removing its outside target")
    func deleteUnlinksASymlinkAmongTheEstateEntriesWithoutFollowingIt() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let target = scratch.root.appendingPathComponent("outside-file")
        let bytes = Data("outside bytes stay".utf8)
        try bytes.write(to: target)
        let link = scratch.victim.directory.appendingPathComponent("outside-link")
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: target)
        var disposalCalls = 0
        var lines: [String] = []

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        try await DbDeleteCommand.performDelete(
            name: "victim", yes: true, authority: StubAuthority(.allow),
            confirm: { _ in false },
            disposeKey: { _ in disposalCalls += 1; return [] }, readEstateID: { _ in Self.estateID }, disposeIdentityKey: { _ in },
            catalog: &scratch.catalog, report: { lines.append($0) })

        #expect(!FileManager.default.fileExists(atPath: link.path))
        #expect(try Data(contentsOf: target) == bytes)
        #expect(!FileManager.default.fileExists(atPath: scratch.victim.directory.path))
        #expect(disposalCalls == 1)
        #expect(lines == ["Estate 'victim' deleted."])
        #expect(scratch.catalog.record(named: "victim") == nil)
        try #require(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") == nil)
    }

    /// Twin of the Rust
    /// `commands::db::tests::delete_after_a_key_removal_failure_keeps_the_record_and_a_rerun_finishes`.
    /// A failure to remove the estate's key, after its entries are gone, fails
    /// the delete and keeps both the catalog record and the emptied directory.
    /// A fresh, re-authenticated delete then finds that directory, disposes of
    /// the key, removes the directory and removes the record, and prints the
    /// ordinary success line. Here the failure is a Keychain disposal error,
    /// thrown as `DbFailure`.
    @Test("a Keychain failure keeps the record and the emptied directory for an authenticated retry, which then finishes")
    func deleteAfterAKeyRemovalFailureKeepsTheRecordAndARerunFinishes() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let authority = StubAuthority(.allow)
        let keychainError = NSError(domain: "StubKeychain", code: -25293,
                                    userInfo: [NSLocalizedDescriptionKey: "stub Keychain failure"])
        let directory = scratch.victim.directory
        let databaseURL = scratch.victim.databaseURL
        var disposedURLs: [URL] = []
        let disposeKey: (URL) -> [any Error] = { url in
            #expect(isEmptyDirectory(directory), "the entries go before the key, and the emptied directory stays until the key is gone")
            disposedURLs.append(url)
            return disposedURLs.count == 1 ? [keychainError] : []
        }

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        var thrown: Error?
        do {
            try await DbDeleteCommand.performDelete(name: "victim", yes: true, authority: authority,
                                                    confirm: { _ in false }, disposeKey: disposeKey, readEstateID: { _ in Self.estateID }, disposeIdentityKey: { _ in },
                                                    catalog: &scratch.catalog)
        } catch {
            thrown = error
        }

        #expect(thrown is DbFailure, "a Keychain failure must fail the delete, not warn and succeed")
        let message = thrown.map { String(describing: $0) } ?? "no error was thrown"
        #expect(message == "could not remove Keychain key for estate 'victim': \(keychainError). The catalog record is kept; rerun `mootx01 db delete victim` to finish the removal.")
        let error = try #require(thrown)
        #expect(DbDeleteCommand.exitCode(for: error) == .failure)
        #expect(DbDeleteCommand.fullMessage(for: error) == "Error: could not remove Keychain key for estate 'victim': \(keychainError). The catalog record is kept; rerun `mootx01 db delete victim` to finish the removal.")
        #expect(isEmptyDirectory(directory), "the emptied directory is the rerun marker, so it stays after the failed key disposal")
        #expect(disposedURLs == [databaseURL])
        #expect(authority.requestedTiers == [.secret])
        try #require(scratch.catalog.record(named: "victim") != nil)
        try #require(scratch.catalogIsScratch)
        try #require(try persisted().record(named: "victim") != nil)

        // A fresh command loads the retained record, whose emptied directory still exists.
        scratch.catalog = try persisted()
        var rerunLines: [String] = []
        try await DbDeleteCommand.performDelete(name: "victim", yes: true, authority: authority,
                                                confirm: { _ in false }, disposeKey: disposeKey, readEstateID: { _ in Self.estateID }, disposeIdentityKey: { _ in },
                                                catalog: &scratch.catalog,
                                                report: { rerunLines.append($0) })

        #expect(rerunLines == ["Estate 'victim' deleted."],
                "the rerun finishes the removal, so it prints the ordinary success line")
        #expect(authority.requestedTiers == [.secret, .secret], "a retry authenticates again")
        #expect(disposedURLs == [databaseURL, databaseURL], "both attempts use the record's database URL")
        #expect(!FileManager.default.fileExists(atPath: directory.path))
        #expect(scratch.catalog.record(named: "victim") == nil)
        #expect(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") == nil)
    }

    /// Twin of the Rust `commands::db::tests::relist_unavailable_key_directory_refuses`.
    /// The removal closure makes the directory unlistable (mode 0o300, not 000,
    /// so it stays inspectable) as it removes the last entry. The re-list before
    /// the key disposal then fails, so the delete refuses with the
    /// "install key ... is unavailable" line and keeps the key and the record.
    /// The mode is restored before the scratch tree is removed.
    @Test("a key directory that cannot be listed after its entries are removed refuses the delete, and keeps the key and the record",
          .enabled(if: geteuid() != 0, "POSIX mode 0o300 does not deny root's listing"))
    func relistUnavailableKeyDirectoryRefuses() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let record = scratch.victim
        let directory = record.directory
        let entries = Self.entryNames(directory)
        try #require(!entries.isEmpty, "the fixture must have entries to remove")
        var remaining = entries.count
        var keyDisposals = 0
        var thrown: Error?
        // Declared after tearDown, so it runs first: the listing mode is restored
        // before the scratch tree is removed.
        defer { try? FileManager.default.setAttributes([.posixPermissions: 0o700], ofItemAtPath: directory.path) }

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        do {
            try await DbDeleteCommand.performDelete(
                name: "victim", yes: true, authority: StubAuthority(.allow),
                confirm: { _ in false },
                disposeKey: { _ in keyDisposals += 1; return [] },
                readEstateID: { _ in Self.estateID },
                disposeIdentityKey: { _ in },
                catalog: &scratch.catalog,
                removeEntry: { entry in
                    try FileManager.default.removeItem(at: entry)
                    remaining -= 1
                    if remaining == 0 {
                        try FileManager.default.setAttributes([.posixPermissions: 0o300], ofItemAtPath: directory.path)
                    }
                })
        } catch {
            thrown = error
        }

        let message = thrown.map { String(describing: $0) } ?? "no error was thrown"
        #expect(thrown is DbFailure, "an unlistable key directory fails the delete")
        #expect(message.contains("install key at \(directory.path) is unavailable: list the key directory:"),
                "the refusal names the key directory as unavailable")
        #expect(keyDisposals == 0, "the db key is not disposed of when the key directory cannot be listed")
        #expect(FileManager.default.fileExists(atPath: directory.path), "the emptied directory stays")
        #expect(scratch.catalog.record(named: "victim") == record)
        try #require(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") == record)
    }
}
#endif
