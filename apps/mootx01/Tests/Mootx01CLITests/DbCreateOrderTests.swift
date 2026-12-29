// DbCreateOrderTests.swift
//
// `mootx01 db create` mints the estate's Keychain key before the manifest
// records the estate as encrypted, as the Rust port does (ruling R-102,
// point 1). When the provider reported `.minted`, a failed create cleans up in
// delete's order (R-216): the directory guard runs first, then the directory's
// entries are removed, then the minted key is disposed of, then the empty
// directory is removed. A refusal (an inspection failure, such as an unreadable
// parent, included) or an entry-removal failure keeps the key and reports
// incomplete cleanup. Disposer errors also report incomplete cleanup, and so
// does a failure to remove the empty directory after disposal. Only completed
// cleanup says "Nothing was created". Non-minted cleanup removes the directory
// without disposing any key. Every other origin (`.existing`,
// `.recreatedFromBackup`, `.restoredFromBackup`) is never disposed, because that
// key may belong to an estate whose data is still on disk. A throwing provider
// returns no origin, so nothing is disposed. The plaintext path never asks for a key.
//
// Drives the same `DbCreateCommand.performCreate` used by `run`, with stub key
// providers on a scratch catalog. The manifest-writer and directory-remover seams
// inject failures at the production boundaries. The stubs never reach the real
// Keychain, and the catalog's configuration directory is redirected to a temporary
// directory, so the user's real catalog is never read or written.
//
// Nested inside `DrainClosesEstateTests`: the configuration redirect is one
// process-wide value, and that suite's `.serialized` trait is recursive, so this
// suite never overlaps another that swaps it. Each test also re-checks that the
// catalog file is the scratch one before any step that writes it.
//
// The fixtures are in DbCreateOrderTests+Fixtures.swift and +Scratch.swift; the
// cleanup and registered-first tests in the +CleanupKeepsKey, +CleanupDisposal
// and +RegisteredFirst files beside this one.
// One behaviour's tests, kept whole: the small-files test rule allows up to 300 lines.

#if os(macOS)
import ArgumentParser
import Darwin
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01
import Mootx01TestSupport

extension DrainClosesEstateTests {
@Suite("db create mints the key first", .serialized)
struct DbCreateOrderTests {

    @Test("the key is provided while the manifest is still absent, and the estate is then recorded encrypted")
    func keyBeforeManifest() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a create")
        let recorder = KeyRecorder(origin: .minted)

        let created = try DbCreateCommand.performCreate(
            value: "gate", noEncrypt: false, now: Self.now,
            provideKey: recorder.provide, disposeKey: recorder.dispose,
            catalog: &scratch.catalog)

        #expect(recorder.provisionCalls.count == 1)
        let call = try #require(recorder.provisionCalls.first)
        #expect(!call.manifestExisted, "the manifest must not name the estate encrypted before its key exists")
        #expect(call.directoryExisted, "the estate directory exists when the key is provided")
        #expect(created.registered)
        #expect(try EstateCatalog.readManifest(of: created.record).encryption == .encrypted)
        #expect(scratch.catalog.record(named: "gate") != nil)
        #expect(try persisted().record(named: "gate") != nil)
        #expect(recorder.disposedURLs.isEmpty, "a create that succeeds disposes nothing")
    }

    @Test("a key provider that throws leaves no directory, no manifest and no registration, and disposes nothing")
    func failingKeyLeavesNothing() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a create")
        let recorder = KeyRecorder(failure: StubKeyError.refused)
        let record = scratch.record(for: "gate")

        #expect(throws: DbFailure.self) {
            _ = try DbCreateCommand.performCreate(
                value: "gate", noEncrypt: false, now: Self.now,
                provideKey: recorder.provide, disposeKey: recorder.dispose,
                catalog: &scratch.catalog)
        }
        #expect(recorder.provisionCalls.count == 1, "the key provider was asked before the create failed")
        #expect(!FileManager.default.fileExists(atPath: record.directory.path))
        #expect(!FileManager.default.fileExists(atPath: record.manifestURL.path))
        #expect(recorder.disposedURLs.isEmpty, "a provider that throws returns no origin, so no key is disposed")
        #expect(scratch.catalog.record(named: "gate") == nil)
        #expect(try persisted().record(named: "gate") == nil)
    }

    @Test("a failed registration after the key was minted disposes that key, and removes the directory and manifest")
    func failedRegistrationUndoesCreate() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a create")
        let recorder = KeyRecorder(origin: .minted)
        let record = scratch.record(for: "gate")
        try Self.blockCatalogWrite(scratch)

        #expect(throws: DbFailure.self) {
            _ = try DbCreateCommand.performCreate(
                value: "gate", noEncrypt: false, now: Self.now,
                provideKey: recorder.provide, disposeKey: recorder.dispose,
                catalog: &scratch.catalog)
        }
        #expect(recorder.provisionCalls.count == 1, "the key was provided before registration failed")
        #expect(recorder.disposedURLs == [record.databaseURL], "the key this create minted is disposed")
        #expect(!FileManager.default.fileExists(atPath: record.directory.path))
        #expect(!FileManager.default.fileExists(atPath: record.manifestURL.path))
    }

    @Test("a failed registration after the key already existed leaves that key in place, and removes the directory and manifest")
    func failedRegistrationKeepsPreexistingKey() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a create")
        let recorder = KeyRecorder(origin: .existing)
        let record = scratch.record(for: "gate")
        try Self.blockCatalogWrite(scratch)

        #expect(throws: DbFailure.self) {
            _ = try DbCreateCommand.performCreate(
                value: "gate", noEncrypt: false, now: Self.now,
                provideKey: recorder.provide, disposeKey: recorder.dispose,
                catalog: &scratch.catalog)
        }
        #expect(recorder.provisionCalls.count == 1, "the key was provided before registration failed")
        #expect(recorder.disposedURLs.isEmpty, "a key reported as .existing is never disposed")
        #expect(!FileManager.default.fileExists(atPath: record.directory.path))
        #expect(!FileManager.default.fileExists(atPath: record.manifestURL.path))
    }

    @Test("a failed registration after the key came from a backup leaves that key in place, and removes the directory and manifest",
          arguments: [EstateOpenPosture.KeyOrigin.recreatedFromBackup, .restoredFromBackup])
    func failedRegistrationKeepsBackupKey(origin: EstateOpenPosture.KeyOrigin) throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a create")
        let recorder = KeyRecorder(origin: origin)
        let record = scratch.record(for: "gate")
        try Self.blockCatalogWrite(scratch)

        #expect(throws: DbFailure.self) {
            _ = try DbCreateCommand.performCreate(
                value: "gate", noEncrypt: false, now: Self.now,
                provideKey: recorder.provide, disposeKey: recorder.dispose,
                catalog: &scratch.catalog)
        }
        #expect(recorder.provisionCalls.count == 1, "the key was provided before registration failed")
        #expect(recorder.disposedURLs.isEmpty, "a key reported as \(origin) is never disposed")
        #expect(!FileManager.default.fileExists(atPath: record.directory.path))
        #expect(!FileManager.default.fileExists(atPath: record.manifestURL.path))
    }

    @Test("--no-encrypt never asks for a key and records the estate plaintext")
    func plaintextNeverAsksForKey() throws {
        var scratch = try DbCreateScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before a create")
        let recorder = KeyRecorder()

        let created = try DbCreateCommand.performCreate(
            value: "gate", noEncrypt: true, now: Self.now,
            provideKey: recorder.provide, disposeKey: recorder.dispose,
            catalog: &scratch.catalog)

        #expect(recorder.provisionCalls.isEmpty, "the plaintext path asks for no key")
        #expect(recorder.disposedURLs.isEmpty)
        #expect(try EstateCatalog.readManifest(of: created.record).encryption == .plaintext)
        #expect(scratch.catalog.record(named: "gate") != nil)
    }
}
}
#endif
