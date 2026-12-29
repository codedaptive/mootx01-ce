// DbCreateOrderTests+RegisteredFirst.swift
//
// The db create key-order suite's registered-first tests (S-268): a selector the
// registered lookup matches is refused before any effect.
// One behaviour's tests, kept whole: the small-files test rule allows up to 300 lines.

#if os(macOS)
import ArgumentParser
import Darwin
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01
import Mootx01TestSupport

extension DrainClosesEstateTests.DbCreateOrderTests {
    // MARK: - registered first (S-268)
    //
    // A selector the owner's registered lookup matches names a registered estate.
    // Create refuses it before the directory, key, manifest, provision and
    // registration effects. The Rust port's paired tests use the `registered_first_` prefix.

    @Test("registeredFirst: a path that is a registered estate's directory is refused before any effect, even with --no-encrypt")
    func registeredFirstCreateExactPathWithNoEncryptRefusesBeforeAnyEffect() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a register")
        let estate = scratch.directory("estates/gate")
        try scratch.catalog.register(name: "gate", directory: estate)
        let catalogBefore = scratch.catalog
        let recorder = KeyRecorder()
        var manifestWrites = 0
        var cleanupSteps = 0
        var thrown: (any Error)?

        do {
            _ = try DbCreateCommand.performCreate(
                value: estate.path, noEncrypt: true, now: Self.now,
                provideKey: recorder.provide, disposeKey: recorder.dispose,
                catalog: &scratch.catalog,
                writeManifest: { _, _ in manifestWrites += 1 },
                removeDirectory: { _ in cleanupSteps += 1 },
                removeEntry: { _ in cleanupSteps += 1 })
        } catch { thrown = error }

        #expect((thrown as? DbRefusal) == DbRefusal("an estate named 'gate' is already registered"))
        #expect(recorder.provisionCalls.isEmpty, "no key is asked for")
        #expect(recorder.disposedURLs.isEmpty, "no key is disposed")
        #expect(manifestWrites == 0, "no manifest is written")
        #expect(cleanupSteps == 0, "no cleanup runs")
        #expect(!FileManager.default.fileExists(atPath: estate.path), "the estate directory is not created")
        #expect(scratch.catalog == catalogBefore, "the catalog is unchanged")
    }

    @Test("registeredFirst: a registered estate's path without --no-encrypt is named as registered, before any key is asked for")
    func registeredFirstCreateExactPathWithoutNoEncryptRefusesBeforeKey() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a register")
        let estate = scratch.directory("estates/gate")
        try scratch.catalog.register(name: "gate", directory: estate)
        let catalogBefore = scratch.catalog
        let recorder = KeyRecorder(origin: .minted)
        var manifestWrites = 0
        var thrown: (any Error)?

        do {
            _ = try DbCreateCommand.performCreate(
                value: estate.path, noEncrypt: false, now: Self.now,
                provideKey: recorder.provide, disposeKey: recorder.dispose,
                catalog: &scratch.catalog,
                writeManifest: { _, _ in manifestWrites += 1 })
        } catch { thrown = error }

        #expect((thrown as? DbRefusal) == DbRefusal("an estate named 'gate' is already registered"))
        #expect(recorder.provisionCalls.isEmpty, "no key is asked for")
        #expect(recorder.disposedURLs.isEmpty, "no key is disposed")
        #expect(manifestWrites == 0, "no manifest is written")
        #expect(!FileManager.default.fileExists(atPath: estate.path), "the estate directory is not created")
        #expect(scratch.catalog == catalogBefore, "the catalog is unchanged")
    }

    @Test("registeredFirst: a path through a linked parent to a registered estate's absent directory is refused before any effect")
    func registeredFirstCreateAliasedAbsentTailRefusesBeforeAnyEffect() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a register")
        let real = scratch.directory("real")
        try FileManager.default.createDirectory(at: real, withIntermediateDirectories: true)
        let alias = scratch.directory("alias")
        try FileManager.default.createSymbolicLink(at: alias, withDestinationURL: real)
        let estate = real.appendingPathComponent("hub", isDirectory: true)
        try scratch.catalog.register(name: "work", directory: estate)
        let catalogBefore = scratch.catalog
        let recorder = KeyRecorder()
        var manifestWrites = 0
        var thrown: (any Error)?

        do {
            _ = try DbCreateCommand.performCreate(
                value: alias.appendingPathComponent("hub").path, noEncrypt: true, now: Self.now,
                provideKey: recorder.provide, disposeKey: recorder.dispose,
                catalog: &scratch.catalog,
                writeManifest: { _, _ in manifestWrites += 1 })
        } catch { thrown = error }

        #expect((thrown as? DbRefusal) == DbRefusal("an estate named 'work' is already registered"))
        #expect(recorder.provisionCalls.isEmpty, "no key is asked for")
        #expect(manifestWrites == 0, "no manifest is written")
        #expect(!FileManager.default.fileExists(atPath: estate.path), "the estate directory is not created, through the link or otherwise")
        #expect(scratch.catalog == catalogBefore, "the catalog is unchanged")
    }

    /// Twin of the Rust
    /// `commands::db::tests::registered_first_create_case_qualified_path_in_folding_parent_refuses_before_any_effect`:
    /// the branch where the parent folds letter case. The other branch is the next test.
    @Test("registeredFirst: a path differing from a registered estate's directory only in letter case is refused where its parent folds letter case, before any effect")
    func registeredFirstCreateCaseQualifiedPathInFoldingParentRefusesBeforeAnyEffect() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a register")
        let parent = scratch.directory("estates")
        try FileManager.default.createDirectory(at: parent, withIntermediateDirectories: true)
        guard try probeParentFoldsLetterCase(parent) else {
            try Test.cancel("this host keeps letter case distinct in the estates parent, so the folded match does not run here; the distinct-case test runs instead")
        }
        let estate = scratch.directory("estates/gate")
        try scratch.catalog.register(name: "gate", directory: estate)
        let catalogBefore = scratch.catalog
        let recorder = KeyRecorder()
        var manifestWrites = 0
        var cleanupSteps = 0
        var thrown: (any Error)?

        do {
            _ = try DbCreateCommand.performCreate(
                value: scratch.directory("estates/GATE").path, noEncrypt: true, now: Self.now,
                provideKey: recorder.provide, disposeKey: recorder.dispose,
                catalog: &scratch.catalog,
                writeManifest: { _, _ in manifestWrites += 1 },
                removeDirectory: { _ in cleanupSteps += 1 },
                removeEntry: { _ in cleanupSteps += 1 })
        } catch { thrown = error }

        #expect((thrown as? DbRefusal) == DbRefusal("an estate named 'gate' is already registered"))
        #expect(recorder.provisionCalls.isEmpty, "no key is asked for")
        #expect(recorder.disposedURLs.isEmpty, "no key is disposed")
        #expect(manifestWrites == 0, "no manifest is written")
        #expect(cleanupSteps == 0, "no cleanup runs")
        #expect(!FileManager.default.fileExists(atPath: estate.path), "the estate directory is not created")
        #expect(scratch.catalog == catalogBefore, "the catalog is unchanged")
    }

    /// Twin of the Rust
    /// `commands::db::tests::registered_first_create_case_distinct_path_in_distinct_parent_is_unmatched`:
    /// the branch where the parent keeps letter case distinct.
    @Test("registeredFirst: where its parent keeps letter case distinct, a path differing only in letter case is an unmatched, separate directory")
    func registeredFirstCreateCaseDistinctPathInDistinctParentIsUnmatched() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a register")
        let parent = scratch.directory("estates")
        try FileManager.default.createDirectory(at: parent, withIntermediateDirectories: true)
        guard try !probeParentFoldsLetterCase(parent) else {
            try Test.cancel("this host folds letter case in the estates parent, so the distinct-case branch does not run here; the folded-match test runs instead")
        }
        try Self.createCaseVariantAsSeparateEstate(&scratch)
    }

    /// No name to probe in the parent: the registered lookup has no answer and compares
    /// the absent tail exactly, so a letter-case variant is a separate estate on every host.
    @Test("registeredFirst: with no name to probe in its parent, a path differing only in letter case is compared exactly and is a separate, unmatched directory")
    func registeredFirstCreateCaseVariantWithoutProbeIsUnmatched() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a register")
        try FileManager.default.createDirectory(at: scratch.directory("estates"), withIntermediateDirectories: true)
        try Self.createCaseVariantAsSeparateEstate(&scratch)
    }

    @Test("registeredFirst: a registered bare name is refused as registered before the directory check, with no effect")
    func registeredFirstCreateBareNameRefusesBeforeDirectoryCheck() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a register")
        let estate = scratch.catalog.directory(forBareName: "gate")
        try FileManager.default.createDirectory(at: estate, withIntermediateDirectories: true)
        try scratch.catalog.register(name: "gate", directory: estate)
        let catalogBefore = scratch.catalog
        let recorder = KeyRecorder(origin: .minted)
        var manifestWrites = 0
        var thrown: (any Error)?

        do {
            _ = try DbCreateCommand.performCreate(
                value: "gate", noEncrypt: false, now: Self.now,
                provideKey: recorder.provide, disposeKey: recorder.dispose,
                catalog: &scratch.catalog,
                writeManifest: { _, _ in manifestWrites += 1 })
        } catch { thrown = error }

        #expect((thrown as? DbRefusal) == DbRefusal("an estate named 'gate' is already registered"))
        #expect(recorder.provisionCalls.isEmpty, "no key is asked for")
        #expect(manifestWrites == 0, "no manifest is written")
        #expect(scratch.catalog == catalogBefore, "the catalog is unchanged")
    }

    @Test("registeredFirst: an unmatched path with --no-encrypt is still created plaintext, and asks for no key")
    func registeredFirstCreateUnmatchedPathWithNoEncryptCreatesPlaintext() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a create")
        try scratch.catalog.register(name: "work", directory: scratch.directory("estates/work"))
        let estate = scratch.directory("estates/gate")
        let recorder = KeyRecorder()

        let created = try DbCreateCommand.performCreate(
            value: estate.path, noEncrypt: true, now: Self.now,
            provideKey: recorder.provide, disposeKey: recorder.dispose,
            catalog: &scratch.catalog)

        #expect(!created.registered)
        #expect(created.record.directory.path == estate.path)
        #expect(try EstateCatalog.readManifest(of: created.record).encryption == .plaintext)
        #expect(recorder.provisionCalls.isEmpty, "the plaintext path asks for no key")
        #expect(scratch.catalog.record(named: "gate") == nil)
        #expect(scratch.catalog.record(named: "work") != nil)
    }

    @Test("registeredFirst: an unmatched path without --no-encrypt is still refused as unregistered, before any effect")
    func registeredFirstCreateUnmatchedPathWithoutNoEncryptStillRefusesBeforeAnyEffect() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a create")
        try scratch.catalog.register(name: "work", directory: scratch.directory("estates/work"))
        let estate = scratch.directory("elsewhere/gate")
        let catalogBefore = scratch.catalog
        let recorder = KeyRecorder()
        var manifestWrites = 0
        var thrown: (any Error)?

        do {
            _ = try DbCreateCommand.performCreate(
                value: estate.path, noEncrypt: false, now: Self.now,
                provideKey: recorder.provide, disposeKey: recorder.dispose,
                catalog: &scratch.catalog,
                writeManifest: { _, _ in manifestWrites += 1 })
        } catch { thrown = error }

        #expect((thrown as? DbRefusal) == DbRefusal("'\(estate.path)' would be an unregistered estate, and only a registered estate can be encrypted. Pass --no-encrypt, or create it by name and register it."))
        #expect(recorder.provisionCalls.isEmpty, "no key is asked for")
        #expect(manifestWrites == 0, "no manifest is written")
        #expect(!FileManager.default.fileExists(atPath: estate.path), "the estate directory is not created")
        #expect(scratch.catalog == catalogBefore, "the catalog is unchanged")
    }
}
#endif
