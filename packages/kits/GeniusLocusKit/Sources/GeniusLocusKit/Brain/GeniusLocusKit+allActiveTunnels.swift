import Foundation
import os
import CorpusKit
import MootProductIdentity
import LocusKit
import QueueKit

public extension GeniusLocusKit {

    /// All confirmed-active, non-retired tunnels across all wings.
    ///
    /// OMEGA uses this to enumerate the active dreamed-tunnel population before
    /// applying its retire predicate (`isDreamed AND not reinforced`). Only
    /// tunnels with `lifecycle == .active` (confirmed) and `isRetired == false`
    /// are returned — proposed, withdrawn, and superseded tunnels are excluded.
    /// OMEGA must not retire a proposed tunnel that has not yet been reviewed.
    /// Full tunnel history is reachable via `allTunnels(in:)`. Delegates to
    /// `Estate.allActiveTunnels()`.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if the handle is stale.
    func allActiveTunnels(in handle: EstateHandle) async throws -> [Tunnel] {
        let estate = try estate(for: handle)
        return try await estate.allActiveTunnels()
    }
}
