// reopenAndWire.swift
// Reopens a provisioned GLK estate on SQLite, for the encoder activation and
// embedding-provider consumption suites.

import Foundation
import LocusKit
import PersistenceKit
@testable import GeniusLocusKit

/// Reopen a provisioned GLK estate the way serve does: `open`, then
/// `wireSubstores`, which reads the manifest's `embedding_provider` key and
/// applies the provisioned embedding provider.
/// Provisioning is creation only (S-234 R-3), so a reopen never goes through provision.
func reopenAndWire(_ kit: GeniusLocusKit, url: URL, owner: OwnerCredentials) async throws -> EstateHandle {
    let storage = try sqliteStorageAt(url)
    let handle = try await kit.open(storage: storage, owner: owner,
                                    identityKeyStore: InMemoryEstateIdentityKeyStore(), now: reopenWiringInstant)
    try await kit.wireSubstores(for: handle, kind: .glk, backingStorage: storage, now: reopenWiringInstant)
    return handle
}
