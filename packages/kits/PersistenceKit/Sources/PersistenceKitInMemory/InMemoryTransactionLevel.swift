// InMemoryTransactionLevel.swift

import Foundation
import PersistenceKit
import SubstrateTypes

/// Where one transaction level began: the state to restore and, for a nested
/// level, how many buffered events the outer levels already held.
struct InMemoryTransactionLevel: Sendable {
    let id: UUID
    let snapshot: InMemoryState
    let outermost: Bool
    let rowEventMark: Int
    let blobEventMark: Int
}
