// DbRefusalExitCodeTests+Create.swift
//
// The db refusals exit-code suite's create refusals (S1-S4), driven through
// `DbCreateCommand.performCreate`.

#if os(macOS)
import ArgumentParser
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

extension DrainClosesEstateTests.DbRefusalExitCodeTests {
    // MARK: - create (S1-S4), through performCreate

    @Test("creating a name that is already registered exits 1 with one line, no usage text")
    func createAlreadyRegisteredExitsOne() throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a create")
        try scratch.catalog.register(name: "work", directory: scratch.directory("estates/work"))
        var thrown: (any Error)?

        do {
            _ = try DbCreateCommand.performCreate(
                value: "work", noEncrypt: false, now: Self.now,
                provideKey: nil, disposeKey: Self.noDisposal, catalog: &scratch.catalog)
        } catch { thrown = error }

        let error = try #require(thrown, "a registered name must be refused")
        #expect(Mootx01.exitCode(for: error) == .failure, "the already-registered refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: an estate named 'work' is already registered",
                "the already-registered refusal prints one line, with no usage text")
    }

    @Test("creating an unregistered path without --no-encrypt exits 1 with one line, no usage text")
    func createUnregisteredPathWithoutNoEncryptExitsOne() throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a create")
        let directory = scratch.directory("elsewhere/gate")
        var thrown: (any Error)?

        do {
            _ = try DbCreateCommand.performCreate(
                value: directory.path, noEncrypt: false, now: Self.now,
                provideKey: nil, disposeKey: Self.noDisposal, catalog: &scratch.catalog)
        } catch { thrown = error }

        let error = try #require(thrown, "an unregistered path that is encrypted must be refused")
        #expect(Mootx01.exitCode(for: error) == .failure, "the unregistered-encrypted refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: '\(directory.path)' would be an unregistered estate, and only a registered estate can be encrypted. Pass --no-encrypt, or create it by name and register it.",
                "the unregistered-encrypted refusal prints one line, with no usage text")
        #expect(!FileManager.default.fileExists(atPath: directory.path), "nothing is created on refusal")
    }

    @Test("creating over an existing directory exits 1 with one line, no usage text")
    func createExistingDirectoryExitsOne() throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a create")
        let existing = scratch.catalog.directory(forBareName: "dup")
        try FileManager.default.createDirectory(at: existing, withIntermediateDirectories: true)
        var thrown: (any Error)?

        do {
            _ = try DbCreateCommand.performCreate(
                value: "dup", noEncrypt: false, now: Self.now,
                provideKey: nil, disposeKey: Self.noDisposal, catalog: &scratch.catalog)
        } catch { thrown = error }

        let error = try #require(thrown, "an existing directory must be refused")
        #expect(Mootx01.exitCode(for: error) == .failure, "the existing-directory refusal exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: '\(existing.path)' already exists; delete it or choose another name",
                "the existing-directory refusal prints one line, with no usage text")
        #expect(FileManager.default.fileExists(atPath: existing.path), "the existing directory is left in place")
    }

    @Test("a create whose manifest cannot be written exits 1 with the nothing-created line, no usage text")
    func createFailedNothingCreatedExitsOne() throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a create")
        let record = scratch.catalog.directory(forBareName: "gate")
        var thrown: (any Error)?

        do {
            _ = try DbCreateCommand.performCreate(
                value: "gate", noEncrypt: false, now: Self.now,
                provideKey: Self.mintedKey, disposeKey: Self.noDisposal, catalog: &scratch.catalog,
                writeManifest: { _, _ in throw ExitCodeStubFailure(text: "stub manifest failure") })
        } catch { thrown = error }

        let error = try #require(thrown, "a manifest write failure must fail the create")
        #expect(Mootx01.exitCode(for: error) == .failure, "the failed create exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: could not prepare estate 'gate': stub manifest failure. Nothing was created. Use --no-encrypt to create an unencrypted estate.",
                "the failed create prints one line, with no usage text")
        #expect(!FileManager.default.fileExists(atPath: record.path), "completed cleanup leaves no estate directory")
    }

    @Test("a failed create whose cleanup also fails exits 1 with the cleanup line, no usage text")
    func createFailedCleanupIncompleteExitsOne() throws {
        var scratch = try Scratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a create")
        let record = scratch.catalog.directory(forBareName: "gate")
        var thrown: (any Error)?

        do {
            _ = try DbCreateCommand.performCreate(
                value: "gate", noEncrypt: false, now: Self.now,
                provideKey: Self.existingKey, disposeKey: Self.noDisposal, catalog: &scratch.catalog,
                writeManifest: { _, _ in throw ExitCodeStubFailure(text: "stub manifest failure") },
                removeDirectory: { _ in throw ExitCodeStubFailure(text: "stub removal failure") })
        } catch { thrown = error }

        let error = try #require(thrown, "a manifest write failure must fail the create")
        #expect(Mootx01.exitCode(for: error) == .failure, "the failed create with incomplete cleanup exits 1, not EX_USAGE")
        #expect(Mootx01.fullMessage(for: error) == "Error: could not prepare estate 'gate': stub manifest failure. Cleanup did not finish: stub removal failure",
                "the incomplete-cleanup line prints one line, with no usage text")
        #expect(FileManager.default.fileExists(atPath: record.path), "the directory stays when its removal fails")
    }
}
#endif
