// GeniusLocusKit+preferenceTable.swift — GeniusLocusKit
//
// The preferences table of an open estate (the table: EstatePreferenceTable.swift).

import Foundation
import PersistenceKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// The preferences table of the estate `handle` names.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` for a handle not in the
    ///   estate registry (stale or mid-close).
    func preferenceTable(for handle: EstateHandle) throws -> EstatePreferenceTable {
        EstatePreferenceTable(storage: try openStorage(handle), estateID: handle.estateUUID)
    }
}
