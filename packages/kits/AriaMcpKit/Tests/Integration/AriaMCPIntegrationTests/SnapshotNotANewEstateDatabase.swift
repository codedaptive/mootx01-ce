// SnapshotNotANewEstateDatabase.swift: thrown when a snapshot vector test's fresh in-memory storage does not classify
// as a new estate database.

import GeniusLocusKit

struct SnapshotNotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}
