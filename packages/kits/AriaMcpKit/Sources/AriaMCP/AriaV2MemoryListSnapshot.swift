// The decoded, authorized memory-list snapshot.

import AriaMCPWire
import CryptoKit
import Foundation
import PersistenceKit

/// The post-decode result of a bounded `Storage.captureInventorySnapshot`.
/// The provider must capture drawers and nodes atomically, strictly decode
/// relevant rows/ancestry, recheck access, apply the fixed bulk-export
/// authorization ceiling, apply the requested scope, and return the complete
/// authorized current state. It must never omit a corrupt relevant row or
/// return a partial inventory.
public struct AriaV2MemoryListSnapshot: Sendable, Equatable {
    public let estateID: UUID
    public let authorizationGeneration: String
    public let rows: [AriaV2MemoryListRow]

    public init(estateID: UUID, authorizationGeneration: String, rows: [AriaV2MemoryListRow]) {
        self.estateID = estateID
        self.authorizationGeneration = authorizationGeneration
        self.rows = rows
    }
}
