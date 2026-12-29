// openInMemoryEstate.swift
// Creates and opens an InMemory estate, for the dreaming queue and signal queue
// suites.

import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

/// Open an InMemory estate owned by `ownerIdentifier`.
func openInMemoryEstate(ownerIdentifier: String) async throws -> (GeniusLocusKit, EstateHandle) {
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory))
    let owner = OwnerCredentials(ownerIdentifier: ownerIdentifier)
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
    let kit = GeniusLocusKit()
    let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
    return (kit, handle)
}
