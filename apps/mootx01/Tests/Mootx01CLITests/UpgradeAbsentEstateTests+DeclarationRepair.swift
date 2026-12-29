// UpgradeAbsentEstateTests+DeclarationRepair.swift
//
// The upgrade absent estate suite's stale plaintext declaration gates (a) to (d):
// which declarations the upgrade repairs to encrypted, which it keeps, and the
// fail-closed removal.
// One behaviour's tests, kept whole: the small-files test rule allows up to 300 lines.

#if os(macOS)
import ArgumentParser
import Foundation
@_spi(Testing) import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing
@testable import MootInstallerCore
@testable import mootx01

extension DrainClosesEstateTests.UpgradeAbsentEstateTests {
    /// Gate (a). A v1.18 plaintext declaration for an estate with no database file predates the
    /// 1.19 posture rule, so it is not an owner's choice. The upgrade removes it; the ordinary
    /// refresh then provides the key and writes an encrypted 1.19 manifest, and the first open
    /// creates ciphertext. Custody here is the in-memory stub, so no db.key file is written; the
    /// Rust subprocess gate asserts db.key itself.
    @Test func upgradeV118PlaintextDeclarationRepairsToEncryptedCiphertext() async throws {
        let scratch = try Scratch(posture: .plaintext, format: .v1_18)
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        #expect(EstateOpenPosture.fileState(at: scratch.record.databaseURL) == .absent)
        let provider = Provider()
        try await Self.run(provider)
        #expect(provider.calls.count == 1, "the repaired estate must reach the key provider once")
        let manifest = try EstateCatalog.readManifest(of: scratch.record)
        #expect(manifest.encryption == .encrypted, "the stale plaintext declaration must not survive the upgrade")
        #expect(manifest.formatVersion == .v1_19)
        #expect(EstateOpenPosture.fileState(at: scratch.record.databaseURL) == .absent)

        // The first open takes the encryption the manifest now declares, with the custody bytes
        // the stub returned. The production open would mint through the Keychain (S-161).
        let opened: EstateEncryptionConfig = manifest.encryption == .encrypted
            ? .fullDatabase(key: provider.key) : .plaintext
        try await Self.firstOpen(scratch.record, encryption: opened)
        #expect(EstateOpenPosture.fileState(at: scratch.record.databaseURL) == .ciphertext)
    }

    /// Gate (a'), upgrade half. The same v1.18 plaintext declaration, with key provision forced
    /// to fail. The repair removes the declaration before the refresh asks for a key, and a
    /// refused key writes no manifest, so the estate directory holds no estate.json, no db.key
    /// and no database file. The refused key is reported and is not a step failure, so the
    /// upgrade still completes (S-193 items 3 and 4, gate (a')): an estate that declares nothing
    /// over an absent file opens only encrypted or is refused, never plaintext.
    /// The open half is NOT asserted in Swift: the Swift open mints through the real Keychain
    /// (GeniusLocusKit EstateOpenPosture.swift :437-450), which S-161 and R288 forbid in tests.
    /// The Rust subprocess gate covers the open half with a refusing file custody.
    @Test func upgradeV118PlaintextWithRefusedKeyLeavesNoDeclaration() async throws {
        let scratch = try Scratch(posture: .plaintext, format: .v1_18)
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        let provider = Provider(fails: true)
        let outcome = try await Self.runCapturingStdout(provider)
        #expect(outcome.thrown == nil,
                "a refused key must not fail the upgrade, got \(String(describing: outcome.thrown))")
        #expect(outcome.stdout.contains("estate manifest not refreshed: no install key for \(scratch.record.directory.path)"),
                "the refused key is reported; stdout: \(outcome.stdout)")
        #expect(provider.calls.count == 1, "the repaired estate must reach the key provider once")
        // The run went on past the refresh: the model package step, a later step, printed its line.
        #expect(outcome.stdout.contains(Self.modelPackagesLine),
                "the steps after the refresh ran; stdout: \(outcome.stdout)")
        #expect(!FileManager.default.fileExists(atPath: scratch.record.manifestURL.path),
                "a refused key must leave no plaintext declaration behind")
        #expect(!FileManager.default.fileExists(atPath: scratch.record.directory.appendingPathComponent("db.key").path))
        #expect(EstateOpenPosture.fileState(at: scratch.record.databaseURL) == .absent)
    }

    /// Gate (b). An explicit v1.19 plaintext declaration is the owner's own choice (`install
    /// --no-encrypt`). The repair must leave it alone: the manifest bytes are identical after the
    /// upgrade, no key is asked for, and the first open resolves to plaintext.
    @Test func upgradeAbsentPlaintextEntryKeepsPlaintext() async throws {
        let scratch = try Scratch(posture: .plaintext, format: .v1_19)
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        let before = try Data(contentsOf: scratch.record.manifestURL)
        let provider = Provider()
        try await Self.run(provider)
        #expect(provider.calls.isEmpty)
        #expect(try Data(contentsOf: scratch.record.manifestURL) == before,
                "an explicit 1.19 plaintext declaration must keep its bytes")
        #expect(try EstateCatalog.readManifest(of: scratch.record).encryption == .plaintext)
        #expect(EstateOpenPosture.fileState(at: scratch.record.databaseURL) == .absent)
        #expect(!FileManager.default.fileExists(atPath: scratch.record.directory.appendingPathComponent("db.key").path))

        let resolved = try EstateOpenPosture.resolveWithKeyOrigin(for: scratch.record)
        #expect(resolved.keyOrigin == nil, "a plaintext declaration never takes a key")
        try await Self.firstOpen(scratch.record, encryption: resolved.encryption)
        #expect(EstateOpenPosture.fileState(at: scratch.record.databaseURL) == .plaintext)
    }

    /// Gate (b2). A pre-manifest `no-encrypt` marker is the owner's plaintext choice, recorded
    /// before estate.json existed. The fold writes the declaration at 1.19 and removes the marker
    /// before the repair runs. The repair's marker clause also refuses while the marker is present,
    /// so a fold that fails still leaves the declaration alone. Either way: no key, plaintext.
    @Test func upgradeV118PlaintextWithLegacyMarkerStaysPlaintext() async throws {
        let scratch = try Scratch(posture: .plaintext, format: .v1_18)
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        try Data().write(to: scratch.record.legacyEncryptionOptOutURL)
        let provider = Provider()
        try await Self.run(provider)
        #expect(provider.calls.isEmpty, "a legacy plaintext choice must never ask for a key")
        let manifest = try EstateCatalog.readManifest(of: scratch.record)
        #expect(manifest.encryption == .plaintext)
        #expect(manifest.formatVersion == .v1_19, "the fold stamps the declaration at 1.19 before the refresh")
        #expect(manifest.created == Scratch.fixtureCreated, "the fold keeps the declaration's creation stamp")
        #expect(!FileManager.default.fileExists(atPath: scratch.record.legacyEncryptionOptOutURL.path),
                "the fold removes the marker")
        #expect(EstateOpenPosture.fileState(at: scratch.record.databaseURL) == .absent)
    }

    @Test func upgradeV118PlaintextWithPlaintextDatabaseClearsDeclaration() async throws {
        let scratch = try Scratch(posture: .plaintext, format: .v1_18)
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        try await Self.firstOpen(scratch.record, encryption: .plaintext)
        try #require(EstateOpenPosture.fileState(at: scratch.record.databaseURL) == .plaintext)
        let provider = Provider()
        try await Self.run(provider)
        #expect(provider.calls.isEmpty)
        #expect(!FileManager.default.fileExists(atPath: scratch.record.manifestURL.path))
    }

    @Test func upgradeV118PlaintextWithZeroLengthDatabaseClearsDeclaration() async throws {
        let scratch = try Scratch(posture: .plaintext, format: .v1_18)
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        #expect(FileManager.default.createFile(atPath: scratch.record.databaseURL.path, contents: Data()))
        try #require(EstateOpenPosture.fileState(at: scratch.record.databaseURL) == .empty)
        let provider = Provider()
        try await Self.run(provider)
        #expect(provider.calls.isEmpty)
        #expect(!FileManager.default.fileExists(atPath: scratch.record.manifestURL.path))
    }

    /// Gate (d), route level. The repair condition holds, but the real removal cannot write: the
    /// estate directory is made read-only, so `removeManifest` fails with `unwritableCatalog`. The
    /// route must fail closed: no key is provided, estate.json keeps its bytes, no db.key or
    /// database file appears, the route exits non-zero, and the route's failure line names the
    /// estate, its directory and the manifest the removal could not remove. Nothing before the removal writes
    /// into the directory, so the failure is the removal's own. The mode is restored in tearDown.
    @Test func upgradeV118PlaintextWithFailedRemovalFailsClosed() async throws {
        let scratch = try Scratch(posture: .plaintext, format: .v1_18)
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        let directory = scratch.record.directory
        let before = try Data(contentsOf: scratch.record.manifestURL)
        // 0o555: read and traverse for everyone, write for nobody, so the unlink of estate.json fails.
        try FileManager.default.setAttributes([.posixPermissions: 0o555], ofItemAtPath: directory.path)
        try #require(!FileManager.default.isWritableFile(atPath: directory.path),
                     "the estate directory must refuse writes for this gate")
        let provider = Provider()
        let outcome = try await Self.runCapturingStdout(provider)
        // The typed failure names the refresh-manifest step and carries the owner's removal
        // error as thrown (S-134), the way the Rust port keeps its EstateCatalogError.
        #expect(Self.failedStep(outcome.thrown) == .refreshManifest, "a failed declaration removal must fail the route")
        var carriesOwnerError = false
        if case .estateStep(_, .thrown(let error))? = outcome.thrown,
           case .unwritableCatalog(let url, _)? = error as? EstateCatalogError,
           url.lastPathComponent == "estate.json" { carriesOwnerError = true }
        #expect(carriesOwnerError,
                "the failure must carry the catalog's unwritableCatalog error for estate.json, got \(String(describing: outcome.thrown))")
        // The route's own failure line: it names the estate and its directory, then the error,
        // which names the manifest the removal could not remove.
        let line = try #require(
            outcome.stdout.split(separator: "\n").first { $0.contains("stale plaintext declaration not repaired") },
            "the route must print its declaration-repair failure line")
        #expect(line.contains("estate '\(scratch.record.name)'"), "the printed line must name the estate")
        let named = [directory.path, directory.resolvingSymlinksInPath().path]
        #expect(named.contains(where: { line.contains($0) }),
                "the printed line must name the estate directory")
        #expect(line.contains("estate.json"),
                "the printed line must name the manifest the removal could not remove")
        #expect(provider.calls.isEmpty, "a failed removal must provide no key")
        // No later step ran: the model package step, which prints on every completed run (see
        // upgradeV118PlaintextWithRefusedKeyLeavesNoDeclaration), printed nothing.
        #expect(!outcome.stdout.contains("model packages:"),
                "no step after refresh-manifest may run; stdout: \(outcome.stdout)")
        #expect(try Data(contentsOf: scratch.record.manifestURL) == before,
                "a failed removal must leave estate.json unchanged")
        #expect(!FileManager.default.fileExists(atPath: directory.appendingPathComponent("db.key").path))
        #expect(EstateOpenPosture.fileState(at: scratch.record.databaseURL) == .absent)
    }
}
#endif
