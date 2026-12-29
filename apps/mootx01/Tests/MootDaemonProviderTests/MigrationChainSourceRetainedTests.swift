// MigrationChainSourceRetainedTests.swift
// MootDaemonProviderTests.
//
// Design matrix row 6: one-way forward schema migration end-to-end chain.
// Shared harness: SchemaMigrationChainHarness.swift. The invariants this chain
// asserts are listed in SchemaMigrationChainSupport.swift.

import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Suite 2: Invariant I-B — source retained at every boundary

@Suite("Migration chain — I-B source retained at every durable boundary")
struct MigrationChainSourceRetainedTests {

    /// Proves I-B after a successful migration.
    ///
    /// Regression: if the migrator calls any delete operation on sourceURL
    /// after commit, source.exists would be false.  FileMigrationAuthority
    /// has no delete primitive structurally, but a future refactor could
    /// add one and call it here.
    @Test("source file exists after successful migration to receiptFinal")
    func sourceExistsAfterSuccess() async throws {
        let h = try ChainHarness()
        defer { h.teardown() }

        let outcome = try await h.migrator().run()

        #expect(outcome == .committed)
        #expect(FileManager.default.fileExists(atPath: h.source.path),
                "source must be retained after successful migration — it is the recovery artifact")
    }

    /// Proves I-B: backup is created and retained alongside the source.
    ///
    /// Regression: if the backup is not written (or is removed after commit),
    /// there is no second recovery path for the operator.
    @Test("backup file exists and has the same digest as the source after successful migration")
    func backupMatchesSource() async throws {
        let h = try ChainHarness()
        defer { h.teardown() }

        _ = try await h.migrator().run()

        let backupURL = h.backup.appendingPathComponent(h.source.lastPathComponent)
        #expect(FileManager.default.fileExists(atPath: backupURL.path),
                "backup must exist after migration")
        let sourceData = try Data(contentsOf: h.source)
        let backupData = try Data(contentsOf: backupURL)
        #expect(sourceData == backupData,
                "backup bytes must equal source bytes — they are a pre-quiescence copy")
    }

    /// Proves I-B at the backup failure boundary.
    ///
    /// Regression: if the migrator continued after backup failed (deleting the
    /// source in a hypothetical future refactor), source.exists would be false.
    @Test("source exists when backup fails — no canonical, no copy")
    func sourceExistsAfterBackupFailure() async throws {
        let h = try ChainHarness()
        defer { h.teardown() }

        // Inject a backup failure by making the backup directory a file (write
        // will fail trying to create a subdirectory).
        let obstructed = h.backup
        try Data("obstruction".utf8).write(to: obstructed)

        await #expect(throws: (any Error).self) { _ = try await h.migrator().run() }

        #expect(FileManager.default.fileExists(atPath: h.source.path),
                "source must be retained after backup failure")
        #expect(!FileManager.default.fileExists(atPath: h.canonical.path),
                "canonical must NOT exist after backup failure")
    }

    /// Proves I-B after an idempotent re-run (alreadyCommitted).
    ///
    /// Regression: a re-run that removes the source to "clean up" would break
    /// this assertion. alreadyCommitted must be a true no-op with no
    /// destructive side effects.
    @Test("source exists after idempotent re-run (alreadyCommitted)")
    func sourceExistsAfterIdempotentRun() async throws {
        let h = try ChainHarness()
        defer { h.teardown() }

        _ = try await h.migrator().run()
        let outcome2 = try await h.migrator().run()

        #expect(outcome2 == .alreadyCommitted)
        #expect(FileManager.default.fileExists(atPath: h.source.path),
                "source must be retained after idempotent re-run")
    }
}
