// DbDeleteAuthenticationTests.swift
//
// The `mootx01 db delete` contract (SPEC § 5.14), end to end through
// `performDelete`:
//
// - Owner authentication (ADR-025): the delete runs only when the
//   `UnlockAuthority` approves, `--yes` skips the typed confirmation but never
//   the authentication, and a declined or failed authentication, or a declined
//   confirmation, leaves the estate's files and its catalog record in place.
//   The unregistered name, the active estate and 'default' are refused before
//   anyone is asked.
// - Order and retry (ruling R-217 items 4-6): after the checks and before
//   anything is removed, the estate UUID is read through GeniusLocusKit with no
//   identity-key-store contact, and the Keychain identity key is disposed of.
//   Then the directory's entries, the db key, the emptied directory, and the
//   record. An unreadable UUID warns on stderr and the delete continues without
//   disposing of an identity key. A Keychain disposal failure (identity or db
//   key) fails the delete with `DbFailure` and keeps the record and the
//   emptied directory; an authenticated rerun finds that directory, disposes of
//   the key, removes the directory and removes the record. A failed identity
//   disposal removes nothing, so its rerun finds the entries intact.
// - Success line: `Estate '<name>' deleted.`, printed by every completed delete.
// - Directory guard: after authentication and before anything is removed, an
//   estate directory that is missing (`lstat` ENOENT), a symbolic link (dangling
//   or not), a regular file, or cannot be inspected (an unreadable parent) is
//   refused with `DbRefusal`, and no key is disposed of.
// - Mounted and live-resident refusals (ruling R-242): a mounted, non-active
//   estate is refused with `DbRefusal` before authentication, exiting 1
//   with no usage text, and the active estate keeps its own text. An estate
//   whose `estate.pid` names a live resident is refused as the last check,
//   before the estate-ID read and any removal. A stale marker is not a refusal.
//   An unlistable key directory after the entries go is refused, and keeps the
//   key and the record.
//
// Drives `DbDeleteCommand.performDelete` in-process with stub authorities on
// a scratch catalog: the catalog's configuration directory is redirected to a
// temporary directory for the duration of each test, so the user's real
// catalog is never read or written.
//
// The redirect (`EstateCatalog.configurationDirectoryOverride`) is one
// process-wide value, and `DrainClosesEstateTests` sets and restores it too.
// Swift Testing runs sibling suites in parallel, so two suites swapping it
// can hand one of them the other's directory, or none: a delete test that
// then saved the catalog would write the user's real file. This suite is
// therefore nested inside `DrainClosesEstateTests`, whose `.serialized` trait
// is recursive, so the two never overlap. Each test also re-checks that the
// catalog file is the scratch one before any step that writes it.
//
// The stubs and fixtures are in DbDeleteAuthenticationTests+Stubs.swift and
// +Fixtures.swift. This file holds the authentication and confirmation tests;
// the +PreAuthRefusals, +DirectoryGuard, +LiveResident, +Removal,
// +IdentityKeyDisposal and +IdentityRead files beside it hold the rest.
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

extension DrainClosesEstateTests {
@Suite("db delete requires owner authentication", .serialized)
struct DbDeleteAuthenticationTests {

    @Test("a declined authentication refuses and touches nothing")
    func denyRefuses() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let authority = StubAuthority(.deny)
        var prompted = false

        let failed = try await deleteFailsWithExitFailure(&scratch, yes: false, authority: authority) { _ in
            prompted = true
            return true
        }

        #expect(failed, "a declined authentication must exit as a failure")
        #expect(authority.requestedTiers == [.secret])
        #expect(!prompted, "the typed confirmation comes after authentication")
        #expect(FileManager.default.fileExists(atPath: scratch.victim.databaseURL.path))
        #expect(scratch.catalog.record(named: "victim") != nil)
        #expect(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") != nil)
    }

    @Test("--yes never skips authentication")
    func denyWithYesRefuses() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let authority = StubAuthority(.deny)

        let failed = try await deleteFailsWithExitFailure(&scratch, yes: true, authority: authority) { _ in true }

        #expect(failed, "--yes with a declined authentication must exit as a failure")
        #expect(authority.requestedTiers == [.secret])
        #expect(FileManager.default.fileExists(atPath: scratch.victim.directory.path))
        #expect(scratch.catalog.record(named: "victim") != nil)
        #expect(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") != nil)
    }

    @Test("a failing authentication exits as a failure and touches nothing")
    func failingAuthorityRefuses() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let authority = StubAuthority(.fail)

        let failed = try await deleteFailsWithExitFailure(&scratch, yes: true, authority: authority) { _ in true }

        #expect(failed, "an authentication error must exit as a failure")
        #expect(FileManager.default.fileExists(atPath: scratch.victim.databaseURL.path))
        #expect(scratch.catalog.record(named: "victim") != nil)
        #expect(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") != nil)
    }

    @Test("an approved authentication with the typed confirmation deletes files and record")
    func allowWithConfirmDeletes() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let authority = StubAuthority(.allow)
        var confirmedDirectory: URL?

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        try await DbDeleteCommand.performDelete(name: "victim", yes: false, authority: authority,
                                                confirm: { confirmedDirectory = $0.directory; return true },
                                                disposeKey: { _ in [] }, readEstateID: { _ in Self.estateID }, disposeIdentityKey: { _ in }, catalog: &scratch.catalog)

        #expect(authority.requestedTiers == [.secret])
        #expect(confirmedDirectory == scratch.victim.directory)
        #expect(!FileManager.default.fileExists(atPath: scratch.victim.directory.path))
        #expect(scratch.catalog.record(named: "victim") == nil)
        #expect(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") == nil)
    }

    @Test("an approved authentication with --yes deletes without the typed confirmation")
    func allowWithYesDeletes() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let authority = StubAuthority(.allow)
        var prompted = false
        var lines: [String] = []

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        try await DbDeleteCommand.performDelete(name: "victim", yes: true, authority: authority,
                                                confirm: { _ in prompted = true; return false },
                                                disposeKey: { _ in [] }, readEstateID: { _ in Self.estateID },
                                                disposeIdentityKey: { _ in }, catalog: &scratch.catalog,
                                                report: { lines.append($0) })

        #expect(lines == ["Estate 'victim' deleted."], "removing the files keeps the existing success line")
        #expect(authority.requestedTiers == [.secret])
        #expect(!prompted, "--yes skips the typed confirmation")
        #expect(!FileManager.default.fileExists(atPath: scratch.victim.directory.path))
        #expect(scratch.catalog.record(named: "victim") == nil)
        #expect(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") == nil)
    }

    @Test("an approved authentication with a declined confirmation aborts and touches nothing")
    func allowWithDeclinedConfirmAborts() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }

        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        try await DbDeleteCommand.performDelete(name: "victim", yes: false, authority: StubAuthority(.allow),
                                                confirm: { _ in false }, disposeKey: { _ in [] }, readEstateID: { _ in Self.estateID }, disposeIdentityKey: { _ in }, catalog: &scratch.catalog)

        #expect(FileManager.default.fileExists(atPath: scratch.victim.databaseURL.path))
        #expect(scratch.catalog.record(named: "victim") != nil)
    }

    @Test("a declined typed confirmation reports Aborted. exactly once and leaves the estate untouched")
    func allowWithDeclinedConfirmPrintsAborted() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        let authority = StubAuthority(.allow)
        let databaseBefore = try Data(contentsOf: scratch.victim.databaseURL)
        let manifestBefore = try Data(contentsOf: scratch.victim.manifestURL)
        let catalogBefore = try Data(contentsOf: EstateCatalog.catalogURL)
        var lines: [String] = []
        var confirmations = 0

        try await DbDeleteCommand.performDelete(
            name: "victim", yes: false, authority: authority,
            confirm: { record in
                confirmations += 1
                #expect(record.name == "victim")
                return false
            },
            disposeKey: { _ in
                Issue.record("an aborted delete must not dispose of the database key")
                return []
            },
            readEstateID: { _ in
                Issue.record("an aborted delete must not read the estate identity")
                return Self.estateID
            },
            disposeIdentityKey: { _ in Issue.record("an aborted delete must not dispose of the identity key") },
            catalog: &scratch.catalog,
            report: { lines.append($0) },
            removeEntry: { _ in Issue.record("an aborted delete must not remove an entry") },
            liveResident: { _ in
                Issue.record("an aborted delete must not probe the resident")
                return nil
            })

        #expect(lines == ["Aborted."])
        #expect(confirmations == 1)
        #expect(authority.requestedTiers == [.secret])
        #expect(try Data(contentsOf: scratch.victim.databaseURL) == databaseBefore)
        #expect(try Data(contentsOf: scratch.victim.manifestURL) == manifestBefore)
        try #require(scratch.catalogIsScratch)
        #expect(try Data(contentsOf: EstateCatalog.catalogURL) == catalogBefore)
        #expect(try persisted().record(named: "victim") == scratch.victim)
    }
}
}
#endif
