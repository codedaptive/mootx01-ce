import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit

// VaultBridge.importVaultReconciling, the reconcile apply: candidates plus the notes the estate lacks.
extension VaultBridge {

    /// Import the notes a reconcile must action: the caller's candidate set
    /// union the notes the estate does not hold.
    ///
    /// Reconcile's candidate set comes from diffing the vault against the
    /// export manifest. That answers "what CHANGED since the export" but cannot
    /// answer "what does the estate NOT HAVE": the manifest is written by the
    /// export, so a vault exported and then reconciled diffs against itself and
    /// yields no candidates at all.
    ///
    /// Rather than rescan the vault to cover the gap, the missing set is
    /// COMPUTED. Both signals are already in hand: the caller supplies every
    /// vault path (it just hashed them to build the diff), and the estate
    /// snapshot taken for the import itself carries the identity of every
    /// drawer it holds. A vault path is missing when the estate holds it under
    /// neither identity it could have been imported under:
    ///
    /// - **lineage** — `DrawerMapping.lineageID(forStableSourceKey:)` of the path's stable key.
    ///   This is the identity a foreign note (one that never came from an
    ///   export) is captured under, derived from the path alone with no file
    ///   read.
    /// - **export path** — the `wing/room/slug` path the export would assign
    ///   the drawer. This is what a round-tripped note matches, since such a
    ///   note carries the estate's own `moot_id` in frontmatter and is
    ///   captured under that UUID rather than under the path hash.
    ///
    /// Failing both tests means no drawer answers to that path, so the note is
    /// selected. The tests err toward selecting: an unusual note may be read
    /// when it did not need to be, and the content-idempotent check then skips
    /// it without a write. Erring the other way would drop a note, which is
    /// the defect this path exists to prevent.
    ///
    /// An import into an estate waits while another import into that estate holds it.
    ///
    /// - Parameters:
    ///   - vaultURL: the vault root directory to read.
    ///   - allPaths: every vault-relative note path currently on disk
    ///     (`"Chem/Benzene.md"` form) — the key set of the caller's hash scan.
    ///   - candidatePaths: the added and modified paths from the manifest diff.
    ///   - handle: the estate to import into.
    ///   - now: the operation instant, supplied by the caller (determinism
    ///     rule) and stamped on the audit receipt.
    ///   - mode: encode SPEED (`.foreground` default / `.background`).
    /// - Returns: the `ImportReport` for the selected notes, plus the selected
    ///   set itself (`candidatePaths` ∪ missing). Returning the selection is
    ///   the review gate's audit surface: the tool layer reports exactly what
    ///   was imported, and `reconcileSelection` computes the identical set for
    ///   the dry-run, so apply can never import a note the review step would
    ///   not have listed.
    /// - Throws: `CancellationError` when the task is cancelled while it waits for another
    ///   import into the same estate, before anything is written.
    public func importVaultReconciling(
        at vaultURL: URL,
        allPaths: Set<String>,
        candidatePaths: Set<String>,
        into handle: EstateHandle,
        now: Date,
        progress: VaultProgress? = nil,
        mode: EncodeSpeed = .foreground
    ) async throws -> (report: ImportReport, selectedPaths: Set<String>) {
        // The estate's import exclusion is taken BEFORE the selection snapshot,
        // because that snapshot is the one the captures dedup against: a lineage
        // landing between the snapshot and the captures would be written twice.
        let (report, selected) = try await EstateImportExclusion.shared.withExclusion(handle.estateUUID) {
            // One snapshot serves both the selection below and the import itself —
            // it is a full-hydration scan of every drawer, so taking it twice would
            // cost more than the rescan this method exists to avoid.
            let drawerState = try await existingDrawerState(handle: handle, now: now)
            let selected = candidatePaths.union(missingPaths(
                allPaths: allPaths, candidatePaths: candidatePaths, drawerState: drawerState))
            let notes = try adapter.toIR(vaultURL: vaultURL, includingPaths: selected)
            let report = try await importNotesWindow(
                notes, into: handle, now: now, mode: mode, precomputedDrawerState: drawerState)
            return (report, selected)
        }
        let finished = try await importNotesTail(
            report, into: handle, source: vaultURL.path, now: now, tail: .enqueueOnly)
        return (report: finished, selectedPaths: selected)
    }
}
