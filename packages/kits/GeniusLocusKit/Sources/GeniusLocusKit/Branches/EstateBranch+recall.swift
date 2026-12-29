import Foundation
import MootProductIdentity
import SubstrateTypes
import OSLog
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

extension EstateBranch {
    /// Recall drawers from this branch estate at `now` (the caller's instant,
    /// GENIUSLOCUSKIT_SPEC I-8), draining the stream fully.
    func recall(_ frame: RecallFrame, now: Date) async throws -> [Drawer] {
        let stream = await branchEstate.recall(frame, now: now)
        var rows: [Drawer] = []
        for await page in stream {
            rows.append(contentsOf: page.rows)
        }
        return rows
    }
}
