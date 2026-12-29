// openEstateWithDeterministicCorpusNoIngest.swift
// An InMemory estate with a deterministic Corpus and nothing indexed, for the
// dense lane status and derived-signal drain lane suites.

import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

/// Open an estate and register a deterministic Corpus with no indexed content.
/// The deterministic provider supports embedFloat (returns 32 floats), but the
/// float row store is empty → floatNearest returns .unavailableNoFloatRows.
func openEstateWithDeterministicCorpusNoIngest() async throws
    -> (kit: GeniusLocusKit, handle: EstateHandle) {
    let kit = GeniusLocusKit()
    let owner = OwnerCredentials(ownerIdentifier: "dense-lane-noingest-owner")
    let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
    let storage = InMemoryStorage(configuration: config)
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
    let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

    try await kit.registerCorpus(try await attachedCorpus(kit, handle), for: handle)

    return (kit: kit, handle: handle)
}
