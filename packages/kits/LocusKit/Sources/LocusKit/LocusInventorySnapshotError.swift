import Foundation
import PersistenceKit
import SubstrateTypes

public enum LocusInventorySnapshotError: Error, Sendable, Equatable {
    case corruptRow(table: String, column: String, reason: String)
    case invalidTopology(reason: String)
}
