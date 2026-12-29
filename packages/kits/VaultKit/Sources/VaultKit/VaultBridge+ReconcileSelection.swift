import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit

// VaultBridge.reconcileSelection, the reconcile dry-run set, computed without importing.
extension VaultBridge {

    /// The full set a reconcile apply would import: `candidatePaths` union the
    /// notes the estate does not hold, computed against one estate snapshot
    /// and returned WITHOUT importing anything.
    ///
    /// This is the dry-run half of the review gate: the tool
    /// layer calls it so the dry-run surfaces exactly the set an apply over
    /// the same vault + estate state imports. The computation is shared with
    /// `importVaultReconciling` (`missingPaths`), so the two cannot diverge —
    /// apply can never import a note the dry-run would not have listed.
    ///
    /// Cost: one full-hydration estate snapshot (the same scan the import
    /// itself needs); no note is read from disk.
    ///
    /// - Parameters:
    ///   - allPaths: every vault-relative note path currently on disk.
    ///   - candidatePaths: the changed / needs-review paths from the manifest
    ///     diff.
    ///   - handle: the estate the reconcile targets.
    ///   - now: the instant the drawer-state recall runs at, supplied by the
    ///     caller (idle cross-encoder release, metric stamps; this internal
    ///     read writes no trace rows). No filter reads it, and no VaultKit
    ///     function body reads the wall clock.
    /// - Returns: `candidatePaths` ∪ the missing set.
    public func reconcileSelection(
        allPaths: Set<String>,
        candidatePaths: Set<String>,
        into handle: EstateHandle,
        now: Date
    ) async throws -> Set<String> {
        let drawerState = try await existingDrawerState(handle: handle, now: now)
        return candidatePaths.union(missingPaths(
            allPaths: allPaths, candidatePaths: candidatePaths, drawerState: drawerState))
    }
}
