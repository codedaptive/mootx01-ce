import Foundation

extension VaultResidentService {

    /// Import the vault edits made since `baseline`, before the startup export
    /// writes the estate back, and return the snapshot this drain read.
    ///
    /// The startup import reads the vault after `baseline` was taken, so an edit
    /// landing between that read and the startup export would otherwise be
    /// skipped by the export's recheck and never seen by an import, since the watcher
    /// starts from this drain's snapshot. This reads the vault's
    /// modification dates once and applies any delta with startup
    /// classification: a changed note with no baseline is decided by
    /// `ResidentRestartDecision` (S-36) rather than as a plain vault edit, so, with
    /// a usable stamp, an edit to a note the estate also changed while stopped is
    /// a recorded conflict; a note that already has a baseline takes the baseline check.
    /// Deletions are reported as blocked, as for any watcher delta. An edit made
    /// after this read and before the export's recheck is not seen here: the
    /// export skips that note and the next import decides it (BUG K-901).
    func drainStartupWindow(since baseline: [String: Date]) async -> [String: Date] {
        let snapshot = files.markdownModificationDates()
        let (changed, deleted) = VaultSnapshotDelta.between(previous: baseline, current: snapshot)
        if !changed.isEmpty || !deleted.isEmpty {
            await handleVaultChange(changedPaths: changed, deletedPaths: deleted, classifyStartupNotes: true)
        }
        return snapshot
    }
}
