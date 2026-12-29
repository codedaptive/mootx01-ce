// ResidentAdmissionCapTests.swift
//
// Regression coverage for the per-model float-index admission cap. The gate
// charges a ResidentMemoryLedger (PERSISTENCEKIT_SPEC I-22a); every test here
// hands its stores a private ledger, so no test moves the process-wide
// ResidentMemoryLedger.shared that the rest of the suite charges.
//
// Behaviours tested:
//
//   (a) OVER-CAP: a tiny ledger cap refuses the float-index build, bumps
//       floatIndexAdmissionRefusalCount, and still returns CORRECT query results
//       via the table-scan fallback. The cap must not break queries.
//
//   (b) UNDER-CAP: a generous cap admits the index. floatIndexResident is
//       true, refusal count stays zero, and results are identical to (a) —
//       asserting both paths agree on results is the strongest single assertion.
//
//   (c) UNBOUNDED: .unbounded admits a store that a tiny cap would refuse.
//       This is the explicit user opt-out.
//
//   (d) PROJECTION LITERALS: the admission formula constants asserted against
//       fixed literal inputs so both ports must agree on the same numbers.
//       Any divergence is a failing test, not silent drift.
//
//   (e) ONE CAP FOR TWO STORES: two stores on one ledger whose cap fits one
//       index; the second is refused and answers from the table scan.
//
//   (f) RELEASE ON DROP: once the first store's index is dropped, the second
//       admits.
//
//   (g) RELEASE ON DEINIT: a released store leaves nothing charged.
//
//   (h) NO LEAK: invalidate-and-rebuild cycles leave exactly one charge.
//
//   (i) UNBUILT BUILD RELEASES: a build that reserves but does not cache an
//       index (its full fetch throws, or finds no rows) leaves nothing charged.
//
// Note on cap size in tests:
//   The shared ledger's cap is .systemFraction(0.25). On the build host (128 GiB
//   RAM) that resolves to 32 GiB — no small test corpus will ever exceed it.
//   Behaviours (a) and (c) therefore use .bytes(1) as a stand-in for "any cap the
//   corpus exceeds", not to model the default fraction in production. This
//   exercises the same admission-check branch as the production fraction path.
//   The test is fast because it uses tiny vectors rather than allocating
//   gigabytes of test data.

//
// This file declares the suite and behaviours (a) and (b). The other behaviours live in extensions:
// +UnboundedAndProjection (c, d), +ClockedCases (the d boundary and h), +SharedLedgerRelease (e to g,
// i). Helpers: +Fixtures and +ClockedCases; the full-fetch fault decorator: +FullFetchFaultRowStore
// and +FullFetchFaultStorage.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

// MARK: - Suite

@Suite("ResidentAdmissionCap", .serialized, .scratchDirectory)
struct ResidentAdmissionCapTests {
    // MARK: - Behaviour (a): over-cap degrades but returns correct results

    /// With a one-byte cap the float-index projection always exceeds it,
    /// so the build is refused. The store falls back to the SQLite table scan and
    /// STILL returns the correct nearest-neighbour ordering.
    ///
    /// All three assertions are mandatory:
    ///   1. floatIndexResident == false → the index was NOT cached
    ///   2. refusal count > 0          → the gate fired (not silently skipped)
    ///   3. correct results             → the cap did not break queries
    @Test("over-cap estate: index not resident, refusal counted, query results still correct")
    func overCapDegradesByReturningCorrectResults() async throws {
        // .bytes(1) — always below the projection for any real float row.
        let store = try await makeStore(budget: .bytes(1))
        try await insertTestVectors(into: store)

        let matches = try await store.findNearestFloat(
            probe: probe, modelID: modelID, limit: 2
        )

        // Check 1: index must NOT be resident (cap was enforced).
        #expect(await store.floatIndexResident(for: modelID) == false)

        // Check 2: refusal counter must have incremented.
        #expect(await store.floatIndexAdmissionRefusalCount >= 1)

        // Check 3: table-scan fallback must return correct cosine-ranked results.
        // "near" is an exact direction match → distance 0.
        // "far" is orthogonal → distance 10 000.
        // A cap that breaks queries is not a fix.
        #expect(matches.count == 2)
        #expect(matches[0].itemID == "near")
        #expect(matches[0].distance == 0)
        #expect(matches[1].itemID == "far")
        #expect(matches[1].distance == 10_000)
    }

    // MARK: - Behaviour (b): under-cap stays resident, results identical to (a)

    /// With a generous cap the float-index build is admitted. The index is
    /// resident, the refusal counter stays at zero, and query results are
    /// identical to the over-cap table-scan path — proving both paths agree.
    ///
    /// The result-identity assertion is the strongest single assertion in this
    /// file: if the cached path and the scan path ever diverge in ranking or
    /// distance, this test catches it.
    @Test("under-cap estate: index resident, zero refusals, results identical to table-scan")
    func underCapStaysResidentWithIdenticalResults() async throws {
        // .bytes(Int.max) — no vector count will ever exceed this.
        let store = try await makeStore(budget: .bytes(Int.max))
        try await insertTestVectors(into: store)

        let matches = try await store.findNearestFloat(
            probe: probe, modelID: modelID, limit: 2
        )

        // Check 1: index IS resident (admission succeeded).
        #expect(await store.floatIndexResident(for: modelID) == true)

        // Check 2: refusal counter stays at zero.
        #expect(await store.floatIndexAdmissionRefusalCount == 0)

        // Check 3: results must match the over-cap scan path exactly —
        // same item order, same distances.
        #expect(matches.count == 2)
        #expect(matches[0].itemID == "near")
        #expect(matches[0].distance == 0)
        #expect(matches[1].itemID == "far")
        #expect(matches[1].distance == 10_000)
    }
}
