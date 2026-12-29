// The injection seam for the memory-list snapshot interpreter.

import AriaMCPWire
import CryptoKit
import Foundation
import PersistenceKit

/// Injection seam for the lower persistence/LocusKit snapshot interpreter.
/// ARIA intentionally does not reconstruct drawers from raw storage rows.
public protocol AriaV2MemoryListSnapshotProvider: Sendable {
    func immutableAuthorizedSnapshot(
        estateID: UUID,
        wing: String,
        room: String?,
        filter: String?,
        authorization: AriaV2MemoryListAuthorization
    ) async throws -> AriaV2MemoryListSnapshot
}
