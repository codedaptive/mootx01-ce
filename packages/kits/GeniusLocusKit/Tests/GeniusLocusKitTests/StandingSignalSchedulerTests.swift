import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

// `ProposalKind` is declared in BOTH LocusKit (Int-backed, in
// ProposalOperational.swift) and GeniusLocusKit (string-backed Brain-layer
// taxonomy, in Brain/ProposalKind.swift). This test imports both modules,
// so the bare name is ambiguous. Every `ProposalKind` reference in this
// file is the GLK Brain-layer enum — its cases (`.amend`, `.testPropose`,
// `.other(String)`, …) exist only on the GLK type.
//
// A `GeniusLocusKit.ProposalKind` qualifier does NOT work: the module name
// is shadowed by the same-named `GeniusLocusKit` actor, so the qualifier
// resolves to the actor and fails. The correct disambiguator is a SCOPED
// import of the exact enum — a single-declaration import takes name-lookup
// priority, so the bare `ProposalKind` in this file binds to the GLK enum.
import enum GeniusLocusKit.ProposalKind

/// Tests for the standing-signals scheduler.
///
/// The scheduler dispatches in a single serial lane over QueueKit;
/// these tests assert each of five requirements:
///
/// 1. Registration: a registered signal appears in status with its
///    configured cadence.
/// 2. Serial dispatch: two due signals never run concurrently against
///    one estate; they dispatch in a single serial lane.
/// 3. Status / subscribe: signalStatus reports state transitions and
///    signalSubscribe delivers them.
/// 4. The four emission classes are each accepted and routed per the
///    contract.
/// 5. Determinism: same inputs in, same outputs out.
@Suite("Standing-signals scheduler")
struct StandingSignalSchedulerTests {

    // MARK: - Fixture

    /// Open one estate through `GeniusLocusKit` and return the kit and
    /// handle. Mirrors the helper used in the verb-surface tests so
    /// the scheduler runs against the same composition shape.
    func openOneEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-scheduler-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: t0)
        return (kit, handle)
    }

    /// Reference time used by every test that needs a deterministic
    /// `now`. The conformance gate against the Rust mirror feeds the
    /// same scalar value, so a stable epoch keeps the comparison
    /// reproducible.
    let t0 = Date(timeIntervalSince1970: 1_700_000_000)
}
