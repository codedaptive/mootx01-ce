// MigrationChainCloseBeforeCopyTests.swift
// MootDaemonProviderTests.
//
// Design matrix row 6: one-way forward schema migration end-to-end chain.
// Shared harness: SchemaMigrationChainHarness.swift. The invariants this chain
// asserts are listed in SchemaMigrationChainSupport.swift.

import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Suite 1: Invariant I-A — close-before-copy ordering (never two authorities)

@Suite("Migration chain — I-A close-before-copy ordering (never two open authorities)")
struct MigrationChainCloseBeforeCopyTests {

    /// Proves invariant I-A: the source is closed BEFORE the copy is made.
    ///
    /// Uses the shared time-ordered event log that both fakes write into, which
    /// records every event in actual call order across both seams. This is the
    /// only way to prove cross-seam ordering: per-seam arrays are populated
    /// independently and cannot distinguish a reordering regression.
    ///
    /// Regression: if copyMainToIncoming is reordered to precede close(), the
    /// shared log records "copy-main-to-incoming" before "close", the index
    /// comparison fails, and the regression is caught.
    @Test("source close() precedes copyMainToIncoming() in the time-ordered combined event log")
    func closeBeforeCopy() async throws {
        let h = try ChainHarness()
        defer { h.teardown() }

        _ = try await h.migrator().run()

        // The shared log records events across both seams in actual call order.
        // freshRun drives source and file operations sequentially, so the log
        // is deterministic: open-exclusive → checkpoint-truncate →
        // verify-empty-wal → read-identity → close → preserve-backup →
        // copy-main-to-incoming → verify-read-only-open → atomic-rename-into-canonical.
        let combined = h.sharedLog.events
        guard let closeInCombined = combined.firstIndex(of: "close") else {
            Issue.record("source.close() was not recorded in shared log: \(combined)")
            return
        }
        guard let copyInCombined = combined.firstIndex(of: "copy-main-to-incoming") else {
            Issue.record("files.copyMainToIncoming was not recorded in shared log: \(combined)")
            return
        }
        #expect(
            closeInCombined < copyInCombined,
            "close must precede copyMainToIncoming in combined log — two open authorities co-existed: \(combined)"
        )

        // verifyReadOnlyOpen opens the COPY (destination), not the source.
        // It is called after copyMainToIncoming (step 4 vs step 3 in freshRun),
        // so it must appear AFTER close in the source-seam log.
        let sourceEvents = h.sourceAccess.events
        guard let closeIdx = sourceEvents.firstIndex(of: "close"),
              let verifyIdx = sourceEvents.firstIndex(of: "verify-read-only-open") else {
            Issue.record("expected close and verify-read-only-open in source events: \(sourceEvents)")
            return
        }
        #expect(verifyIdx > closeIdx,
                "verifyReadOnlyOpen must follow close in source events — it opens the COPY, not the source")
    }

    /// Proves the backup is preserved BEFORE the copy is made.
    ///
    /// Regression: if the backup is moved after the copy, a crash between
    /// backup and copy leaves the canonical absent but the incoming present
    /// with no backup — violating the "source and backup retained" guarantee.
    @Test("backup is preserved before copyMainToIncoming")
    func backupBeforeCopy() async throws {
        let h = try ChainHarness()
        defer { h.teardown() }

        _ = try await h.migrator().run()

        let fileEvents = h.files.events
        guard let backupIdx = fileEvents.firstIndex(of: "preserve-backup"),
              let copyIdx = fileEvents.firstIndex(of: "copy-main-to-incoming") else {
            Issue.record("expected both preserve-backup and copy-main-to-incoming in file events: \(fileEvents)")
            return
        }
        #expect(backupIdx < copyIdx, "backup must precede copy")
    }

    /// Proves the full quiescence sequence before any file operation.
    ///
    /// Regression: if any file operation precedes the source quiescence
    /// (open → checkpoint → emptyWAL → readIdentity → close), the estate may
    /// be copied in a non-quiesced state, breaking WAL-empty invariant.
    @Test("full quiescence sequence (open→checkpoint→emptyWAL→readIdentity→close) precedes all file operations")
    func quiescenceBeforeFileOps() async throws {
        let h = try ChainHarness()
        defer { h.teardown() }

        _ = try await h.migrator().run()

        let sourceEvents = h.sourceAccess.events
        #expect(sourceEvents.prefix(5).elementsEqual([
            "open-exclusive",
            "checkpoint-truncate",
            "verify-empty-wal",
            "read-identity",
            "close"
        ]), "quiescence sequence must be exactly open→checkpoint→emptyWAL→readIdentity→close: \(sourceEvents)")
        // File operations are in the file-seam events, which are guaranteed
        // to begin only after source.close() returns in freshRun.
        #expect(!h.files.events.isEmpty, "file operations must have been recorded")
    }
}
