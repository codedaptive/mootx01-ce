// GovernorHNSWReclaimTests.swift
//
// Tests for the AutonomicGovernor `hnswReclaimFired` report flag (K-290 parity).
// Each test's doc comment names its Rust twin (rust/tests/governor_hnsw_reclaim_tests.rs),
// the parity contract `governor-duty-parity`.
//
// The flag is true when REM-BETA was due this tick and an HNSW maintenance
// handle was passed to the governor, so the BETA cycle dispatched
// `reclaimSupersededGenerations` to it. The BETA cycle runs inline inside
// tick(), so the reclaim count is final when tick() returns.
//
// Fixture: FakeGovernorSubstrate, so no estate is opened. Every other cadence
// is Int.max (graph analytics, centrality, preference, topology, pool reduce,
// GC sweep), the pool paths are nil, and no graph-analytics handler is
// installed. The governor builds its dreaming daemon with the HNSW seam the
// test passes, the same value it reports the flag against.
// Every tick test holds the shared Intellectus lock and joins duties inside it:
// BETA reports through an installed HNSW maintenance handle. The no-maintenance
// case reaches no emitter.

import Foundation
import Testing
@testable import NeuronKit

/// Test-local HNSW maintenance seam. Counts `reclaimSupersededGenerations`
/// calls; compaction is a no-op. Actor-isolated, so it is Sendable
/// as the seam requires.
private actor ReclaimCountingHNSWMaintenance: HNSWGraphMaintenance {
    /// Timestamps passed to `reclaimSupersededGenerations(now:)`, in call order.
    private(set) var reclaimCalls: [Date] = []

    func compactFloatIndexTombstones(now: Date) async throws {}

    func reclaimSupersededGenerations(now: Date) async throws {
        reclaimCalls.append(now)
    }

    /// Number of reclaim calls recorded so far.
    func reclaimCount() -> Int {
        reclaimCalls.count
    }
}

@Suite("AutonomicGovernor HNSW reclaim flag (K-290 parity)", .serialized)
struct GovernorHNSWReclaimTests {

    // MARK: - Infrastructure

    /// The REM-BETA instant the vectors use: 1 s past the 7-day cadence measured
    /// from epoch 1 000 000. BETA has never run on a fresh governor, so it is due.
    private let tBeta = Date(timeIntervalSince1970: 1_000_000 + DreamingDaemon.betaCadenceSecs + 1)

    /// Builds a governor over a fresh FakeGovernorSubstrate with the HNSW seam
    /// set as given. Every other cadence is Int.max, the pool paths are nil, and
    /// no graph-analytics handler is installed.
    private func makeGovernor(
        hnswMaintenance: (any HNSWGraphMaintenance)?
    ) -> AutonomicGovernor {
        FakeGovernorSubstrate().makeGovernor(hnswMaintenance: hnswMaintenance)
    }

    // MARK: 5. maintenance installed: BETA sets the flag and reclaims once

    /// Rust twin: `beta_with_maintenance_sets_hnsw_reclaim_fired`.
    @Test("BETA due with an HNSW maintenance handle sets hnswReclaimFired and reclaims once")
    func betaWithMaintenanceSetsHnswReclaimFired() async throws {
        try await withSharedIntellectusLock {
            let maintenance = ReclaimCountingHNSWMaintenance()
            let gov = makeGovernor(hnswMaintenance: maintenance)

            let report = await gov.tick(now: tBeta)

            #expect(report.hnswReclaimFired == true,
                "BETA was due and a maintenance handle was installed, so the flag must be set")
            #expect(await maintenance.reclaimCount() == 1,
                "BETA must dispatch reclaimSupersededGenerations exactly once")
            await gov.stop()
        }
    }

    // MARK: 6. no maintenance: the flag stays false

    /// Rust twin: `beta_without_maintenance_leaves_hnsw_reclaim_fired_false`.
    @Test("BETA due with no HNSW maintenance handle leaves hnswReclaimFired false")
    func betaWithoutMaintenanceLeavesHnswReclaimFiredFalse() async throws {
        try await withSharedIntellectusLock {
            let gov = makeGovernor(hnswMaintenance: nil)

            let report = await gov.tick(now: tBeta)

            #expect(report.hnswReclaimFired == false,
                "with no maintenance handle there is no reclaim dispatch, so the flag must stay false")
            await gov.stop()
        }
    }

    // MARK: 7. a tick 1 s after the BETA run does not re-fire

    /// Rust twin: `tick_before_beta_due_leaves_hnsw_reclaim_fired_false`.
    /// The second tick is 1 s after the BETA run, well inside the 7-day
    /// cadence, so BETA is not due and the flag and the reclaim count hold.
    @Test("a tick 1 s after a BETA run leaves hnswReclaimFired false and does not reclaim again")
    func tickBeforeBetaDueLeavesHnswReclaimFiredFalse() async throws {
        try await withSharedIntellectusLock {
            let maintenance = ReclaimCountingHNSWMaintenance()
            let gov = makeGovernor(hnswMaintenance: maintenance)

            let first = await gov.tick(now: tBeta)
            #expect(first.hnswReclaimFired == true,
                "the tick at t_beta runs BETA, so the flag must be set")

            let second = await gov.tick(now: tBeta.addingTimeInterval(1))
            #expect(second.hnswReclaimFired == false,
                "BETA ran 1 s earlier and is not due again, so the flag must be false")
            #expect(await maintenance.reclaimCount() == 1,
                "the second tick must not dispatch another reclaim")
            await gov.stop()
        }
    }
}
