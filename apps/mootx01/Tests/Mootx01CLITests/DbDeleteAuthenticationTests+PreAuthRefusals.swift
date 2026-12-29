// DbDeleteAuthenticationTests+PreAuthRefusals.swift
//
// The db delete authentication suite's refusals before authentication: the active
// estate, 'default', an unregistered name and a mounted estate (ruling R-242).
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
    /// Twin of the Rust `commands::db::tests::active_refused_before_authentication`.
    /// The active check runs before authentication, so the active estate is
    /// refused with `DbRefusal` and no owner is asked.
    @Test("the active estate is refused before anyone is asked to authenticate")
    func activeRefusedBeforeAuthentication() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        // A non-default active estate, so the active refusal is the one that
        // fires rather than the refusal of `default`.
        try scratch.catalog.activate(name: "victim")
        let authority = StubAuthority(.fail)
        var thrown: Error?

        do {
            try await DbDeleteCommand.performDelete(name: "victim", yes: false,
                                                    authority: authority, confirm: { _ in
                                                        Issue.record("no confirmation before the active refusal")
                                                        return false
                                                    },
                                                    disposeKey: { _ in [] }, readEstateID: { _ in Self.estateID }, disposeIdentityKey: { _ in }, catalog: &scratch.catalog)
        } catch {
            thrown = error
        }

        let error = try #require(thrown, "the active estate must be refused")
        #expect(Mootx01.message(for: error) == "'victim' is the active estate; run `mootx01 db open <other>` first.")
        #expect(Mootx01.exitCode(for: error) == .failure, "the active refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: 'victim' is the active estate; run `mootx01 db open <other>` first.",
                "the active refusal prints one line, with no usage text")
        #expect(authority.requestedTiers.isEmpty)
        #expect(FileManager.default.fileExists(atPath: scratch.victim.databaseURL.path))
        #expect(scratch.catalog.record(named: "victim") != nil)
    }

    /// Twin of the Rust `commands::db::tests::default_refused_before_authentication`.
    /// `default` is refused with `DbRefusal` before authentication, so no
    /// owner is asked and the default estate is not removed.
    @Test("'default' is refused before anyone is asked to authenticate")
    func defaultRefusedBeforeAuthentication() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        let authority = StubAuthority(.allow)
        var thrown: Error?

        do {
            try await DbDeleteCommand.performDelete(name: EstateCatalog.defaultName, yes: true,
                                                    authority: authority, confirm: { _ in true },
                                                    disposeKey: { _ in [] }, readEstateID: { _ in Self.estateID }, disposeIdentityKey: { _ in }, catalog: &scratch.catalog)
        } catch {
            thrown = error
        }

        let error = try #require(thrown, "'default' must be refused")
        #expect(Mootx01.message(for: error) == "cannot delete 'default' (use uninstall --purge).")
        #expect(Mootx01.exitCode(for: error) == .failure, "the default refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: cannot delete 'default' (use uninstall --purge).",
                "the default refusal prints one line, with no usage text")
        #expect(authority.requestedTiers.isEmpty)
    }

    /// Twin of the Rust `commands::db::tests::unknown_estate_refused_before_authentication`.
    /// The name lookup is the first check, so a name the catalog does not hold is
    /// refused with `DbRefusal` before authentication, confirmation or removal.
    @Test("an unregistered name is refused before anyone is asked to authenticate, with the list hint, and nothing is touched")
    func unknownEstateRefusedBeforeAuthentication() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        let record = scratch.victim
        let entries = Self.entryNames(record.directory)
        let catalogBefore = scratch.catalog.records
        let authority = StubAuthority(.allow)
        var thrown: Error?

        do {
            try await DbDeleteCommand.performDelete(name: "ghost", yes: true,
                                                    authority: authority, confirm: { _ in true },
                                                    disposeKey: { _ in [] }, readEstateID: { _ in Self.estateID }, disposeIdentityKey: { _ in }, catalog: &scratch.catalog)
        } catch {
            thrown = error
        }

        let error = try #require(thrown, "an unregistered name must be refused")
        #expect(Mootx01.message(for: error) == "no estate named 'ghost' is registered. Run `mootx01 db list`.")
        #expect(Mootx01.exitCode(for: error) == .failure, "the unknown-name refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: no estate named 'ghost' is registered. Run `mootx01 db list`.",
                "the unknown-name refusal prints one line, with no usage text")
        #expect(authority.requestedTiers.isEmpty, "the unknown-name refusal comes before owner authentication")
        #expect(Self.entryNames(record.directory) == entries, "every estate file stays")
        #expect(FileManager.default.fileExists(atPath: record.directory.path))
        #expect(scratch.catalog.records == catalogBefore, "the in-memory catalog is unchanged")
        try #require(scratch.catalogIsScratch)
        #expect(try persisted().records == catalogBefore, "the persisted catalog is unchanged")
    }

    /// Twin of the Rust `commands::db::tests::mounted_estate_refused_before_authentication`.
    /// Ruling R-242 item 1: a mounted, non-active estate is refused after the
    /// active check and before owner authentication and confirmation, so neither
    /// runs and nothing is touched.
    @Test("a mounted estate is refused before anyone is asked to authenticate, with the unmount line, and nothing is touched")
    func mountedEstateRefusedBeforeAuthentication() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        try scratch.catalog.mount(name: "victim")
        try #require(scratch.catalog.isMounted(name: "victim"), "the fixture mounts the estate")
        let record = scratch.victim
        let entries = Self.entryNames(record.directory)
        let authority = StubAuthority(.allow)
        var confirmations = 0
        var keyDisposals = 0
        var identityDisposals = 0
        var thrown: Error?

        do {
            try await DbDeleteCommand.performDelete(
                name: "victim", yes: false, authority: authority,
                confirm: { _ in confirmations += 1; return true },
                disposeKey: { _ in keyDisposals += 1; return [] },
                readEstateID: { _ in Self.estateID },
                disposeIdentityKey: { _ in identityDisposals += 1 },
                catalog: &scratch.catalog)
        } catch {
            thrown = error
        }

        let error = try #require(thrown, "a mounted estate must be refused")
        #expect(Mootx01.message(for: error) == "'victim' is mounted; run `mootx01 db unmount victim` first.")
        // What the binary does: `MootEntry` runs `Mootx01.main`, whose ArgumentParser
        // exit path these two calls reproduce. Exit 1 and the bare line after
        // `Error: `, with no usage text (R-242 item 1).
        #expect(Mootx01.exitCode(for: error) == .failure, "the mounted refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: 'victim' is mounted; run `mootx01 db unmount victim` first.",
                "the mounted refusal prints one line, with no usage text")
        #expect(authority.requestedTiers.isEmpty, "the mounted refusal comes before owner authentication")
        #expect(confirmations == 0, "the typed confirmation never runs")
        #expect(keyDisposals == 0, "the db key is not disposed of")
        #expect(identityDisposals == 0, "the identity key is not disposed of")
        #expect(Self.entryNames(record.directory) == entries, "every estate file stays")
        #expect(FileManager.default.fileExists(atPath: record.directory.path))
        #expect(scratch.catalog.record(named: "victim") == record)
        #expect(scratch.catalog.isMounted(name: "victim"), "the mount stays")
        try #require(scratch.catalogIsScratch)
        #expect(try persisted().record(named: "victim") == record)
        #expect(try persisted().isMounted(name: "victim"), "the mount stays on disk")
    }

    /// Twin of the Rust `commands::db::tests::active_estate_keeps_active_refusal_text`.
    /// Ruling R-242 item 1: the active check stays first, so the active estate
    /// keeps its own text even though it also counts as mounted.
    @Test("the active estate keeps its own refusal text, even though it counts as mounted")
    func activeEstateKeepsActiveRefusalText() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a delete")
        try scratch.catalog.activate(name: "victim")
        try #require(scratch.catalog.isMounted(name: "victim"), "the active estate counts as mounted")
        let authority = StubAuthority(.fail)
        var thrown: Error?

        do {
            try await DbDeleteCommand.performDelete(name: "victim", yes: true,
                                                    authority: authority, confirm: { _ in
                                                        Issue.record("no confirmation before the active refusal")
                                                        return false
                                                    },
                                                    disposeKey: { _ in [] }, readEstateID: { _ in Self.estateID },
                                                    disposeIdentityKey: { _ in }, catalog: &scratch.catalog)
        } catch {
            thrown = error
        }

        let error = try #require(thrown, "the active estate must be refused")
        #expect(Mootx01.message(for: error) == "'victim' is the active estate; run `mootx01 db open <other>` first.")
        #expect(Mootx01.exitCode(for: error) == .failure, "the active refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: 'victim' is the active estate; run `mootx01 db open <other>` first.",
                "the active refusal prints one line, with no usage text")
        #expect(authority.requestedTiers.isEmpty)
        #expect(FileManager.default.fileExists(atPath: scratch.victim.databaseURL.path))
        #expect(scratch.catalog.record(named: "victim") != nil)
    }
}
#endif
