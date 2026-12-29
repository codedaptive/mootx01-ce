// One suite's tests (257 lines): the test rule keeps one suite under 300 lines in one file.
import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// Estate convergence adversarial matrix: migration state machine ordering, crash matrix at
// every durable boundary, idempotent resume, quarantine/rollback/recoveryRequired,
// source never deleted. Harness: EstateConvergenceSupport.swift; fakes:
// EstateConvergenceFakes.swift.
//
// Every clock and byte of randomness is injected. No test touches
// any real estate, provider directory, or Keychain: filesystem work happens
// in per-test scratch directories, Keychain work in recording fakes.
// Shared fixtures: EstateConvergenceSupport.swift.

// MARK: - 7. Migration state machine and crash matrix

@Suite("Migration state machine — ordering, receipts, crash convergence")
struct MigrationMachineTests {

    @Test("the happy path runs staged-receipt BEFORE rename and finalizes committed after (KONG-3)")
    func happyPathOrdering() async throws {
        let harness = try MigratorHarness()
        defer { harness.teardown() }
        let migrator = harness.migrator()
        let outcome = try await migrator.run()
        #expect(outcome == .committed)
        // The durable receipt is committed.
        let receipt = try harness.receipts.load()
        #expect(receipt?.state == .committed)
        // Canonical exists with the source's bytes; source retained.
        #expect(FileManager.default.fileExists(atPath: harness.canonical.path))
        #expect(FileManager.default.fileExists(atPath: harness.source.path))
        // Ordering: quiesce (checkpoint → empty-wal → close) precedes copy;
        // backup precedes rename; rename happens exactly once.
        let events = harness.files.recorded
        #expect(events.filter { $0 == "rename" }.count == 1)
        let sourceEvents = harness.sourceAccess.recorded
        #expect(sourceEvents.firstIndex(of: "checkpoint")! < sourceEvents.firstIndex(of: "empty-wal")!)
        #expect(sourceEvents.firstIndex(of: "empty-wal")! < sourceEvents.firstIndex(of: "close")!)
    }

    @Test("crash between staged receipt and rename converges to safe retry with source retained")
    func crashBeforeRename() async throws {
        let harness = try MigratorHarness()
        defer { harness.teardown() }
        harness.files.crashAt = .rename
        let migrator = harness.migrator()
        await #expect(throws: DaemonProviderError.migrationFault(.injectedFailure)) {
            _ = try await migrator.run()
        }
        // Durable state: staged receipt, no canonical.
        #expect(try harness.receipts.load()?.state == .staged)
        #expect(!FileManager.default.fileExists(atPath: harness.canonical.path))
        #expect(FileManager.default.fileExists(atPath: harness.source.path))
        // Resume: safe retry completes.
        harness.files.crashAt = .none
        let resumed = harness.migrator()
        let outcome = try await resumed.run()
        #expect(outcome == .committed)
        #expect(try harness.receipts.load()?.state == .committed)
    }

    @Test("crash at the PRE-RENAME copy verification leaves no canonical and resumes to committed")
    func crashAtPreRenameVerification() async throws {
        let harness = try MigratorHarness()
        defer { harness.teardown() }
        // The destination verification that runs BEFORE the rename (the
        // incoming copy's read-only open) — distinct from the post-rename
        // resume verification exercised below.
        harness.sourceAccess.crashAt = .verify
        let migrator = harness.migrator()
        await #expect(throws: DaemonProviderError.migrationFault(.injectedFailure)) {
            _ = try await migrator.run()
        }
        // Pre-staging failure: no receipt, no canonical, source retained.
        #expect(try harness.receipts.load() == nil)
        #expect(!FileManager.default.fileExists(atPath: harness.canonical.path))
        #expect(FileManager.default.fileExists(atPath: harness.source.path))
        harness.sourceAccess.crashAt = .none
        let outcome = try await harness.migrator().run()
        #expect(outcome == .committed)
        #expect(FileManager.default.fileExists(atPath: harness.source.path))
    }

    @Test("crash BETWEEN rename and finalize resumes staged+canonical to verify-and-finalize")
    func crashBetweenRenameAndFinalize() async throws {
        let harness = try MigratorHarness()
        defer { harness.teardown() }
        // Fail exactly the finalize write: the staged receipt is already
        // durable and the rename has already happened.
        harness.crashingReceipts.failWriteOfState = .committed
        await #expect(throws: DaemonProviderError.migrationFault(.injectedFailure)) {
            _ = try await harness.migrator().run()
        }
        // The durable crash state this test exists to create: staged receipt
        // WITH a canonical estate present, lineage intact.
        #expect(try harness.receipts.load()?.state == .staged)
        #expect(FileManager.default.fileExists(atPath: harness.canonical.path))
        #expect(FileManager.default.fileExists(atPath: harness.source.path))
        #expect(harness.crashingReceipts.recordedStates == [.staged])
        let renamesBefore = harness.files.recorded.filter { $0 == "rename" }.count
        #expect(renamesBefore == 1)

        // Resume: verify-and-finalize — never a second copy or rename.
        harness.crashingReceipts.failWriteOfState = nil
        let outcome = try await harness.migrator().run()
        #expect(outcome == .committed)
        #expect(try harness.receipts.load()?.state == .committed)
        #expect(harness.files.recorded.filter { $0 == "rename" }.count == renamesBefore)
        #expect(harness.files.recorded.filter { $0 == "copy" }.count == 1)
        // The resume path verified the CANONICAL file (not the incoming copy).
        #expect(harness.sourceAccess.recorded.filter { $0 == "verify-destination" }.count == 2)
        #expect(FileManager.default.fileExists(atPath: harness.source.path))
    }

    @Test("the grant material is removed after committed success, absence verified")
    func grantMaterialRemovedAfterCommit() async throws {
        let harness = try MigratorHarness()
        defer { harness.teardown() }
        #expect(FileManager.default.fileExists(atPath: harness.grantMaterial.path))
        let outcome = try await harness.migrator().run()
        #expect(outcome == .committed)
        #expect(!FileManager.default.fileExists(atPath: harness.grantMaterial.path))
        // Idempotent: a second run over the committed receipt still reports
        // clean rather than tripping on the already-removed material.
        #expect(try await harness.migrator().run() == .alreadyCommitted)
    }

    @Test("the receipt records the DERIVED key transition, not a hard-coded one")
    func keyTransitionIsDerived() async throws {
        // Escrowed grant → escrowed-existing-key.
        let escrowed = try MigratorHarness()
        _ = try await escrowed.migrator(keyTransition: .escrowedExistingKey).run()
        #expect(try escrowed.receipts.load()?.keyTransition == .escrowedExistingKey)
        escrowed.teardown()
        // No escrow travelled → shared-existing.
        let shared = try MigratorHarness()
        _ = try await shared.migrator(keyTransition: .sharedExisting).run()
        #expect(try shared.receipts.load()?.keyTransition == .sharedExisting)
        shared.teardown()
    }

    @Test("KeyTransition.derive maps the escrow marker and refuses on an escrow refusal")
    func keyTransitionDerivation() {
        #expect(KeyTransition.derive(
            marker: .escrowed, decision: .useEscrowedKeyAfterReadOnlyVerify
        ) == .escrowedExistingKey)
        #expect(KeyTransition.derive(
            marker: .none, decision: .useEscrowedKeyAfterReadOnlyVerify
        ) == .sharedExisting)
        // A refusal is not a transition: no transaction may be built from it.
        #expect(KeyTransition.derive(
            marker: .escrowed, decision: .refuse(.keyAbsentForCiphertext)
        ) == nil)
        #expect(KeyTransition.derive(
            marker: .none, decision: .refuse(.plaintextRequiresEncryptionUpgrade)
        ) == nil)
    }

    @Test("a committed receipt makes re-running the machine an idempotent no-op")
    func idempotentAfterCommitted() async throws {
        let harness = try MigratorHarness()
        defer { harness.teardown() }
        _ = try await harness.migrator().run()
        let renamesAfterFirst = harness.files.recorded.filter { $0 == "rename" }.count
        let copiesAfterFirst = harness.files.recorded.filter { $0 == "copy" }.count
        let backupsAfterFirst = harness.files.recorded.filter { $0 == "backup" }.count
        let outcome = try await harness.migrator().run()
        #expect(outcome == .alreadyCommitted)
        // Zero ADDITIONAL file work of any kind: no rename, no copy, no backup.
        #expect(harness.files.recorded.filter { $0 == "rename" }.count == renamesAfterFirst)
        #expect(harness.files.recorded.filter { $0 == "copy" }.count == copiesAfterFirst)
        #expect(harness.files.recorded.filter { $0 == "backup" }.count == backupsAfterFirst)
    }

    @Test("a staged+canonical resume whose verification fails QUARANTINES the canonical")
    func stagedCanonicalVerificationFailureQuarantines() async throws {
        let harness = try MigratorHarness()
        defer { harness.teardown() }
        // Reach the exact durable state: staged receipt + canonical present.
        harness.crashingReceipts.failWriteOfState = .committed
        await #expect(throws: DaemonProviderError.migrationFault(.injectedFailure)) {
            _ = try await harness.migrator().run()
        }
        #expect(try harness.receipts.load()?.state == .staged)
        #expect(FileManager.default.fileExists(atPath: harness.canonical.path))
        // Now corrupt the canonical so the resume's digest check fails: the
        // machine must quarantine what it created, never adopt it.
        harness.crashingReceipts.failWriteOfState = nil
        try Data("corrupted-canonical".utf8).write(to: harness.canonical)

        let disposition = try await harness.migrator().runExpectingFailure()
        // STRICT single outcome — no disjunction masking which leg ran.
        #expect(disposition == .quarantined)
        #expect(harness.files.recorded.contains("quarantine"))
        #expect(try harness.receipts.load()?.state == .quarantined)
        // The canonical was RENAMED aside (never unlinked) and is readable in
        // the transaction's quarantine directory.
        #expect(!FileManager.default.fileExists(atPath: harness.canonical.path))
        let quarantined = harness.scratch.url
            .appendingPathComponent("quarantine")
            .appendingPathComponent(harness.canonical.lastPathComponent)
        #expect(FileManager.default.fileExists(atPath: quarantined.path))
        #expect(try Data(contentsOf: quarantined) == Data("corrupted-canonical".utf8))
        // Terminal abort also removed the burnt grant material.
        #expect(!FileManager.default.fileExists(atPath: harness.grantMaterial.path))
        // The source was never deleted or mutated on ANY path.
        #expect(FileManager.default.fileExists(atPath: harness.source.path))
        #expect(try Data(contentsOf: harness.source) == Data("legacy-estate-bytes".utf8))
    }

    @Test("a pre-rename failure with no canonical lands in recoveryRequired, source retained")
    func preRenameFailureRecoveryRequired() async throws {
        let harness = try MigratorHarness()
        defer { harness.teardown() }
        harness.files.crashAt = .rename
        let disposition = try await harness.migrator().runExpectingFailure()
        // STRICT: no canonical exists, so quarantine is impossible.
        #expect(disposition == .recoveryRequired)
        #expect(!harness.files.recorded.contains("quarantine"))
        #expect(try harness.receipts.load()?.state == .recoveryRequired)
        #expect(FileManager.default.fileExists(atPath: harness.source.path))
        #expect(try Data(contentsOf: harness.source) == Data("legacy-estate-bytes".utf8))
        // The immutable backup is RETAINED too: recoveryRequired hands the
        // operator both the source and a recoverable copy of it.
        let backup = harness.scratch.url
            .appendingPathComponent("backup")
            .appendingPathComponent(harness.source.lastPathComponent)
        #expect(FileManager.default.fileExists(atPath: backup.path))
        #expect(try Data(contentsOf: backup) == Data("legacy-estate-bytes".utf8))
        #expect(!FileManager.default.fileExists(atPath: harness.grantMaterial.path))
    }

    @Test("a released lock proof refuses every step (hold-then-verify)")
    func staleLockRefuses() async throws {
        let harness = try MigratorHarness()
        let migrator = harness.migrator()
        harness.handle.release()
        await #expect(throws: DaemonProviderError.lockUnavailable) {
            _ = try await migrator.run()
        }
        harness.scratch.remove()
    }

    @Test("the migration step encodings are enumerated and distinct from arbiter states")
    func stepEncodings() {
        #expect(MigrationStep.allWireEncodings.count == MigrationStep.allCases.count)
        for encoding in MigrationStep.allWireEncodings {
            #expect(!ProviderArbiterState.allWireEncodings.contains(encoding))
        }
        // awaitingMigrationGrant is NOT an arbiter wire state (frozen 12).
        #expect(ProviderArbiterState.allWireEncodings.count == 12)
        #expect(!ProviderArbiterState.allWireEncodings.contains("awaiting-migration-grant"))
    }
}
