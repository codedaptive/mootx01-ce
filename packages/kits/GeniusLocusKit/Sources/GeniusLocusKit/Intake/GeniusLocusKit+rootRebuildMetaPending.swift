import Foundation
import LocusKit

extension GeniusLocusKit {
    func rootRebuildMetaPending(_ estate: Estate) async throws -> Bool {
        try await estate.meta(key: Self.roomRollupPendingMetaKey) == "1"
    }
}
