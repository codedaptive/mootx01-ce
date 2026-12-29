import OSLog

// Vault deletions:
//   Detected by VaultWatcher (file appears in `deletedPaths`). Reported
//   as BlockedVaultDeletion entries in `blockedDeletions`; NEVER applied
//   to the estate. Vault deletions are not authoritative over the estate.

extension VaultResidentService {

    // MARK: - Vault→estate (import direction)

    /// Apply a watcher delta inside the polling cycle, or the startup drain's delta
    /// inside the startup cycle with `classifyStartupNotes`, without reacquiring its
    /// gate. Keep the result under that poll's token for manual and timed callers alike.
    func handleVaultChange(
        changedPaths: [String], deletedPaths: [String], classifyStartupNotes: Bool = false
    ) async {
        let token = ResidentPollContext.token
        var result = ReconcileReport(vaultDeletionsBlocked: deletedPaths.count)
        // Vault deletions: report as blocked, never apply to estate.
        if !deletedPaths.isEmpty {
            let detectedAt = now()
            for path in deletedPaths {
                blockedDeletions.append(BlockedVaultDeletion(vaultPath: path, detectedAt: detectedAt))
                stalePathTexts[path] = nil
                blockedImportDigests[path] = nil
                readTexts.forget(path)
                Self.log.notice("VaultResidentService: vault deletion blocked (estate not modified): \(path, privacy: .public)")
            }
        }
        // Vault changes: import changed notes and any outstanding failed scope.
        if !changedPaths.isEmpty {
            let imported = await importVaultToEstate(
                changedPaths: changedPaths, label: "vault-change", classifyStartupNotes: classifyStartupNotes
            )
            result.syncCount = imported.syncCount
            result.conflictsResolved = imported.conflictsResolved
        }
        if let token {
            pollReports[token] = result
        }
    }

    /// Merge pending failed paths into an attempt. A full-vault scope covers all paths.
    func importPathsIncludingFailure(_ paths: Set<String>?) -> Set<String>? {
        guard let failure = lastImportFailure else { return paths }
        guard let paths, let failedPaths = failure.paths else { return nil }
        return paths.union(failedPaths)
    }
}
