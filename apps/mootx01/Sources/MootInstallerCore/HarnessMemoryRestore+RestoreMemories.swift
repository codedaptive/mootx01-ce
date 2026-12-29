import Foundation

extension HarnessMemoryRestore {
    public static func restoreMemories(
        homeDirectory: URL,
        daemon: some DaemonClient,
        readLine: () -> String?,
        write: (String) -> Void,
        restoreAll: Bool,
        yes: Bool,
        noRestore: Bool
    ) async -> [RestoreResult]? {
        guard !noRestore else {
            write("  Restore skipped (--no-restore).\n")
            return nil
        }
        return await restore(homeDirectory: homeDirectory, daemon: daemon) { slug, fileCount in
            restoreAll || yes || askRestoreProject(slug: slug, fileCount: fileCount, readLine: readLine, write: write)
        }
    }
}
