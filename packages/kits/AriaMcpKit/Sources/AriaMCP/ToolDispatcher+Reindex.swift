import Foundation
import GeniusLocusKit

extension ToolDispatcher {
    /// Shared v2 reindex launch seam. The actor prevents duplicate deferred
    /// work while the selected data-mobility operation is in flight.
    private static let reindexGuard = ReindexGuard()

    static func startReindex(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        now: Date
    ) async -> AriaV2ReindexReceipt {
        guard await reindexGuard.tryStart() else {
            return .alreadyRunning
        }
        Task.detached { [kit] in
            defer { Task { await Self.reindexGuard.finish() } }
            do {
                let count = try await kit.reindexMissing(handle: handle, now: now)
                fputs("reindex: background backfill complete — \(count) drawers indexed to full coverage\n", stderr)
            } catch {
                fputs("reindex: background backfill failed: \(error)\n", stderr)
            }
        }
        return .running
    }
}
