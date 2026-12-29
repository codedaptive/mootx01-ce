// LineageOccupancy.swift
//
// The answer to `DrawerStore.occupiedLineageIDs(among:)`.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

/// The answer to `DrawerStore.occupiedLineageIDs(among:)`: which of the asked
/// lineages the estate already carries, plus how many storage rows the lookup
/// read to decide. `rowsRead` is the observable cost: it is
/// bounded by the rows carrying the asked lineages, never by estate size.
public struct LineageOccupancy: Sendable, Equatable {
    /// The asked lineages carried by at least one drawer row of any kind.
    public let lineageIDs: Set<UUID>
    /// Rows storage returned for the lookup, across all statements.
    public let rowsRead: Int

    /// Create an occupancy answer.
    public init(lineageIDs: Set<UUID>, rowsRead: Int) {
        self.lineageIDs = lineageIDs
        self.rowsRead = rowsRead
    }
}
