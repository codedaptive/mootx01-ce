// DbRefusalExitCodeTests+RegisteredFirst.swift
//
// The db refusals exit-code suite's registered-first tests (S-268): a create or
// register that matches a registered record names that record.
// One behaviour's tests, kept whole: the small-files test rule allows up to 300 lines.

#if os(macOS)
import ArgumentParser
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests.DbRefusalExitCodeTests {
    // MARK: - registered first (S-268): the refusal names the matched record

    @Test("registeredFirst: creating a registered estate's path with --no-encrypt exits 1 with the duplicate line, no usage text")
    func registeredFirstCreateExactPathWithNoEncryptExitsOne() throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a create")
        let estate = scratch.directory("estates/gate")
        try scratch.catalog.register(name: "gate", directory: estate)
        var thrown: (any Error)?

        do {
            _ = try DbCreateCommand.performCreate(
                value: estate.path, noEncrypt: true, now: Self.now,
                provideKey: nil, disposeKey: Self.noDisposal, catalog: &scratch.catalog)
        } catch { thrown = error }

        let error = try #require(thrown, "a registered path must be refused")
        #expect(Mootx01.exitCode(for: error) == .failure, "the duplicate refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: an estate named 'gate' is already registered",
                "the duplicate refusal names the registered estate and prints one line, with no usage text")
    }

    @Test("registeredFirst: creating a registered estate's path without --no-encrypt names the duplicate, not the unregistered refusal")
    func registeredFirstCreateExactPathWithoutNoEncryptNamesDuplicate() throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a create")
        let estate = scratch.directory("estates/gate")
        try scratch.catalog.register(name: "gate", directory: estate)
        var thrown: (any Error)?

        do {
            _ = try DbCreateCommand.performCreate(
                value: estate.path, noEncrypt: false, now: Self.now,
                provideKey: nil, disposeKey: Self.noDisposal, catalog: &scratch.catalog)
        } catch { thrown = error }

        let error = try #require(thrown, "a registered path must be refused")
        #expect(Mootx01.exitCode(for: error) == .failure, "the duplicate refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: an estate named 'gate' is already registered",
                "the duplicate refusal prints one line, with no usage text")
    }

    @Test("registeredFirst: a path through a linked parent names the catalog record, not the path's leaf")
    func registeredFirstCreateAliasedAbsentTailNamesCatalogRecord() throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a create")
        let real = scratch.directory("real")
        try FileManager.default.createDirectory(at: real, withIntermediateDirectories: true)
        let alias = scratch.directory("alias")
        try FileManager.default.createSymbolicLink(at: alias, withDestinationURL: real)
        try scratch.catalog.register(name: "work", directory: real.appendingPathComponent("hub", isDirectory: true))
        var thrown: (any Error)?

        do {
            _ = try DbCreateCommand.performCreate(
                value: alias.appendingPathComponent("hub").path, noEncrypt: true, now: Self.now,
                provideKey: nil, disposeKey: Self.noDisposal, catalog: &scratch.catalog)
        } catch { thrown = error }

        let error = try #require(thrown, "a path to a registered estate through a link must be refused")
        #expect(Mootx01.exitCode(for: error) == .failure, "the duplicate refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: an estate named 'work' is already registered",
                "the duplicate refusal names the catalog record 'work', not the leaf 'hub'")
    }

    @Test("registeredFirst: registering a registered bare name is refused before its missing manifest is read")
    func registeredFirstRegisterBareNameRefusedBeforeMissingManifest() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a register")
        let estate = scratch.catalog.directory(forBareName: "gate")
        try scratch.catalog.register(name: "gate", directory: estate)

        let thrown = await Self.thrownByRun(["db", "register", "gate"])

        let error = try #require(thrown, "a registered bare name must be refused")
        #expect(Mootx01.exitCode(for: error) == .failure, "the duplicate refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: an estate named 'gate' is already registered",
                "the duplicate refusal prints one line, with no usage text, not the missing-manifest line")
    }

    @Test("registeredFirst: registering a registered path whose manifest is missing is refused as registered")
    func registeredFirstRegisterPathRefusedBeforeMissingManifest() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a register")
        let estate = scratch.directory("estates/gate")
        try scratch.catalog.register(name: "gate", directory: estate)

        let thrown = await Self.thrownByRun(["db", "register", estate.path])

        let error = try #require(thrown, "a registered path must be refused")
        #expect(Mootx01.exitCode(for: error) == .failure, "the duplicate refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: an estate named 'gate' is already registered",
                "the duplicate refusal prints one line, with no usage text, not the missing-manifest line")
    }

    @Test("registeredFirst: registering a registered path whose manifest is unreadable is refused before the manifest is read")
    func registeredFirstRegisterPathRefusedBeforeInvalidManifestIsRead() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a register")
        let estate = scratch.directory("estates/gate")
        try FileManager.default.createDirectory(at: estate, withIntermediateDirectories: true)
        try Data("not a manifest".utf8).write(to: EstateRecord(name: "gate", directory: estate).manifestURL)
        try scratch.catalog.register(name: "gate", directory: estate)

        let thrown = await Self.thrownByRun(["db", "register", estate.path])

        let error = try #require(thrown, "a registered path must be refused")
        #expect(Mootx01.exitCode(for: error) == .failure, "the duplicate refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: an estate named 'gate' is already registered",
                "the duplicate refusal prints one line, with no usage text, not a manifest read error")
    }

    @Test("registeredFirst: registering an unmatched path with no manifest keeps the missing-manifest line")
    func registeredFirstRegisterUnmatchedPathKeepsMissingManifestLine() async throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a register")
        let directory = scratch.directory("estates/nomanifest")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)

        let thrown = await Self.thrownByRun(["db", "register", directory.path])

        let error = try #require(thrown, "an unmatched directory with no manifest must be refused")
        #expect(Mootx01.exitCode(for: error) == .failure, "the missing-manifest refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: no estate at \(directory.path): its estate.json is missing",
                "the missing-manifest refusal is unchanged for an unmatched path")
    }

    /// Twin of the Rust test `registered_first_register_valid_registered_path_refuses_as_registered`
    /// in `db.rs`. The catalog names the estate `research`, the directory's leaf is
    /// `vault`, and the manifest is valid: the refusal names the matched record and
    /// nothing is written.
    @Test("registeredFirst: registering a registered path with a valid manifest is refused as registered, with no write")
    func registeredFirstRegisterValidRegisteredPathRefusesAsRegistered() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a register")
        let estate = scratch.directory("archive/vault")
        try Self.writeValidPlaintextManifest(named: "vault", in: estate)
        try scratch.catalog.register(name: "research", directory: estate)
        let catalogBefore = try Data(contentsOf: EstateCatalog.catalogURL)
        let entriesBefore = try FileManager.default.contentsOfDirectory(atPath: estate.path).sorted()

        let thrown = await Self.thrownByRun(["db", "register", estate.path])

        let error = try #require(thrown, "a registered path with a valid manifest must be refused")
        #expect(Mootx01.exitCode(for: error) == .failure, "the duplicate refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: an estate named 'research' is already registered",
                "the duplicate refusal names the matched catalog record 'research', not the leaf 'vault', and prints one line")
        #expect(try Data(contentsOf: EstateCatalog.catalogURL) == catalogBefore, "the catalog bytes are unchanged")
        #expect(try FileManager.default.contentsOfDirectory(atPath: estate.path).sorted() == entriesBefore,
                "the estate directory holds the same files")
        let reloaded = try EstateCatalog.load()
        #expect(reloaded.record(named: "vault") == nil, "no second record is added under the leaf name")
    }

    /// Twin of the Rust test `registered_first_register_valid_unmatched_path_registers`
    /// in `db.rs`. A valid manifest at a path no registered record owns registers
    /// under its leaf name, and the existing record is kept. This test passes on the
    /// old code and the new alike: it is the control that the refusal above applies
    /// only to a matched path, not the red proof.
    @Test("registeredFirst: registering an unmatched path with a valid manifest registers its leaf and keeps existing records")
    func registeredFirstRegisterValidUnmatchedPathRegisters() async throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a register")
        let existing = scratch.directory("estates/research")
        try scratch.catalog.register(name: "research", directory: existing)
        let estate = scratch.directory("archive/vault")
        try Self.writeValidPlaintextManifest(named: "vault", in: estate)

        let thrown = await Self.thrownByRun(["db", "register", estate.path])

        #expect(thrown == nil, "an unmatched valid manifest registers without error")
        let reloaded = try EstateCatalog.load()
        let vault = try #require(reloaded.record(named: "vault"), "the leaf name is registered")
        #expect(vault.directory.path == estate.path, "the new record names the estate directory")
        #expect(vault.kind == .registered, "the new record is registered, not transient")
        #expect(reloaded.record(named: "research")?.directory.path == existing.path, "the existing record is preserved")
        #expect(reloaded.record(named: "default") != nil, "the default record is preserved")
    }
}
#endif
