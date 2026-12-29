// IntegrityHook.swift
//
// Invocation helper for the post-apply integrity hook,
// which runs after an inbound batch so consumers can restore domain invariants.
//
// The hook is an optional closure on SyncManifest, called once per pull batch
// AFTER all records have been applied. Its purpose is to restore cross-row or
// cross-table structural invariants that row-grain conflict policies cannot
// express (orphaned references, re-parenting rules, etc.). ConvergenceKit stays
// ignorant of the invariants themselves; the consumer supplies the logic.

import Foundation
import PersistenceKit

// MARK: - Invocation helper

/// Invoke the post-apply integrity hook after a pull batch, if present.
///
/// Behavioral contract:
/// - Called once per pull cycle, AFTER all records in the batch are applied.
/// - NOT called when the batch applied zero records (empty-batch rule); the
///   guard is enforced both here and at every call site.
/// - A hook throw is counted as ONE additional conflict in the SyncReceipt.
///   The throw does NOT abort the pull cycle — all records were already
///   applied before the hook runs.
/// - Hook-originated writes use the non-sync-tagged write paths (`upsert`,
///   `insert`, `delete` — not `upsertSync` / `insertSync` / `deleteSync`).
///   They carry `origin == .local` and therefore flow into the outbox,
///   satisfying the hook-writes-must-ship invariant.
///
/// - Parameters:
///   - hook: The `postApplyIntegrityHook` from the manifest, or `nil`.
///   - batch: The batch summary constructed by the pull path.
/// - Returns: 1 if the hook threw (counts as one additional conflict), 0 otherwise.
///
/// Package access: callable by both backend modules (`ConvergenceKitFederation`,
/// `ConvergenceKitCloudKit`) within the same Swift package; not public API.
@discardableResult
package func invokeIntegrityHook(
    _ hook: (@Sendable (AppliedBatch) async throws -> Void)?,
    batch: AppliedBatch
) async -> Int {
    guard let hook else { return 0 }
    // Empty-batch guard: the invariant "hook NOT invoked when zero records
    // applied" is enforced at every pull-path call site AND here as a
    // belt-and-suspenders safety net for future callers.
    guard !batch.appliedByTable.isEmpty || !batch.deletedByTable.isEmpty else {
        return 0
    }
    do {
        try await hook(batch)
        return 0
    } catch {
        // Hook failure is non-fatal: the pull already succeeded. Count one
        // conflict so the SyncReceipt reports the failed check. The error is
        // not re-thrown.
        return 1
    }
}
