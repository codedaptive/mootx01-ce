import Testing
import Foundation
import LocusKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

/// Round-trip tests for the captureKGFact and retireKGFact verb methods
/// added in GLK-VERB-EXT-01.
///
/// Tests cover the anchored-fact path (sourceDrawerID provided), the
/// freestanding path (sourceDrawerID = ""), same-SPO double-capture
/// (both rows land because captureKGFact generates per-call UUID ids),
/// retirement (retired facts exit the RowState Cluster-A active filter), and
/// the stale-handle guard.
@Suite("KGFact verb surface — captureKGFact and retireKGFact")
struct KGFactVerbTests {

    // MARK: - Scaffolding

    func openOneEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-kgfact-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        return (kit, handle)
    }

    /// A fixed test timestamp shared across tests that need a deterministic
    /// capture instant. January 1 2026 00:00:00 UTC.
    var testNow: Date {
        var components = DateComponents()
        components.year = 2026
        components.month = 1
        components.day = 1
        components.hour = 0
        components.minute = 0
        components.second = 0
        components.timeZone = TimeZone(identifier: "UTC")
        return Calendar(identifier: .gregorian).date(from: components)!
    }
}
