// GovernorTopologySignatureTests.swift
//
// Tests for the composite topology-change signature used by AutonomicGovernor.
//
// Why a composite: tunnel writes (DrawerStore.addTunnel) and KG-fact writes
// (DrawerStore.addKGFact) are bare row inserts with NO audit event, so an
// audit-event-count watermark cannot see them. graphCentralityScan and
// topologySnapshotDuty therefore compare a composite signature.
//
// `topologyChangeSignature(for:)` returns eleven comma-separated counts: audit
// events, tunnels, KG facts, tunnels retired, endorsed, contested, proposed,
// superseded and withdrawn, then node rows and tombstoned node rows (eleven zeros
// for a closed handle). NeuronKit compares it as an opaque string.
// The centrality duty recomputes when the saved composite differs from the
// current one; the topology duty then loads its inputs and recomputes only if
// the inputs fingerprint moved.
// `preferenceScan` keeps the audit-only watermark, which is correct there because
// recall traces are not affected by tunnels or KG-facts.
//
// Coverage:
//   GeniusLocusKit's TopologyChangeSignatureTests.swift covers the composite
//   signature for empty estates, drawer captures, tunnel writes, KG-fact writes,
//   tunnel review edits, node writes and a closed handle.
//   §2: graphCentralityScan reacts to the fake substrate's composite signature
//     • After first scan, centralityCount meta key holds the composite sig.
//     • After a tunnel-only change, second scan recomputes and updates the sig.
//     • After a KG-fact-only change, second scan recomputes and updates the sig.
//     • On a no-op tick (nothing changed), second scan skips; sig unchanged.
//   §3: both duties store the signature read before their fake inputs load;
//     a tunnel added after the load must be recomputed on the next cadence.
//
// Lock: every §2 and §3 test holds the shared Intellectus lock. graphCentralityScan
// reaches NeuronKit.keystones (EigenvalueCentrality, `centrality.score`) and
// topologySnapshotDuty reaches NeuronKit.graphTopology (`centrality.score` and
// `community.assignment`) over live drawers, emitting into the process-wide
// Intellectus sink. §2 and §3 open no estate. See IntellectusTestLock.swift.

import Foundation
import Testing
import GeniusLocusKit
@testable import NeuronKit

private let t0 = Date(timeIntervalSince1970: 1_750_000_000)

// MARK: - §2: graphCentralityScan + composite signature

@Suite("graphCentralityScan — composite signature watermark (§2)", .serialized)
struct GraphCentralityScanSignatureTests {

    @Test("first scan stores composite signature in centralityCount meta key")
    func firstScanStoresCompositeSignature() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorGraphSubstrate()

            // Set up two drawers + one tunnel so scores are non-empty.
            let d1 = await fake.addDrawer(id: "d1")
            let d2 = await fake.addDrawer(id: "d2")
            await fake.addTunnel(from: d1.id, to: d2.id)

            try await AutonomicGovernor.graphCentralityScan(substrate: fake.substrate, now: t0)

            let savedSig = await fake.meta(key: NeuronKitManifestKey.centralityCount)
            let currentSig = await fake.topologyChangeSignature()

            #expect(savedSig == currentSig,
                "centralityCount meta key must equal the composite signature after a scan")

            let parts = (savedSig ?? "").split(separator: ",")
            #expect(parts.count == 3,
                "stored centralityCount must have three comma-separated counts")

            #expect(parts[1] == "1",
                "tunnel component of stored sig must be 1 after one tunnel was added")
        }
    }

    @Test("graphCentralityScan recomputes after tunnel-only change (bug: audit-only watermark would skip)")
    func scanRecomputesAfterTunnelOnlyChange() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorGraphSubstrate()

            // Step 1: seed two drawers (advance the fake audit component).
            let d1 = await fake.addDrawer(id: "d1")
            let d2 = await fake.addDrawer(id: "d2")

            // Step 2: first scan — computes centrality, saves sig "2,0,0".
            try await AutonomicGovernor.graphCentralityScan(substrate: fake.substrate, now: t0)
            let sigAfterFirstScan = await fake.meta(key: NeuronKitManifestKey.centralityCount)
            #expect(sigAfterFirstScan?.split(separator: ",").count == 3,
                "first scan must store a three-part composite signature")

            // Step 3: add a tunnel — NO audit event; audit count unchanged.
            // An audit-only watermark would incorrectly see "no change" here.
            await fake.addTunnel(from: d1.id, to: d2.id)

            // Step 4: second scan — the composite signature detects tunnelCount advancing
            // ("2,0,0" → "2,1,0") and recomputes, updating centralityCount.
            try await AutonomicGovernor.graphCentralityScan(
                substrate: fake.substrate, now: t0.addingTimeInterval(1))
            let sigAfterSecondScan = await fake.meta(key: NeuronKitManifestKey.centralityCount)

            #expect(sigAfterSecondScan != sigAfterFirstScan,
                "centralityCount must update after a tunnel-only change triggers recompute")

            let parts = (sigAfterSecondScan ?? "").split(separator: ",")
            #expect(parts.count == 3)
            #expect(parts[1] == "1",
                "tunnel component of updated sig must be 1 after one tunnel was added")
        }
    }

    @Test("graphCentralityScan recomputes after KG-fact-only change (bug: audit-only watermark would skip)")
    func scanRecomputesAfterKGFactOnlyChange() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorGraphSubstrate()

            // Step 1: seed a drawer (advance the fake audit component).
            _ = await fake.addDrawer(id: "base")

            // Step 2: first scan — computes centrality, saves sig "1,0,0".
            try await AutonomicGovernor.graphCentralityScan(substrate: fake.substrate, now: t0)
            let sigAfterFirstScan = await fake.meta(key: NeuronKitManifestKey.centralityCount)
            #expect(sigAfterFirstScan?.split(separator: ",").count == 3,
                "first scan must store a three-part composite signature")

            // Step 3: add a KG-fact — NO audit event; audit count unchanged.
            // An audit-only watermark would incorrectly see "no change" here.
            await fake.addKGFact()

            // Step 4: second scan — the composite signature detects kgfactCount advancing
            // ("1,0,0" → "1,0,1") and recomputes, updating centralityCount.
            try await AutonomicGovernor.graphCentralityScan(
                substrate: fake.substrate, now: t0.addingTimeInterval(1))
            let sigAfterSecondScan = await fake.meta(key: NeuronKitManifestKey.centralityCount)

            #expect(sigAfterSecondScan != sigAfterFirstScan,
                "centralityCount must update after a KG-fact-only change triggers recompute")

            let parts = (sigAfterSecondScan ?? "").split(separator: ",")
            #expect(parts.count == 3)
            #expect(parts[2] == "1",
                "kgfact component of updated sig must be 1 after one KG-fact was added")
        }
    }

    @Test("graphCentralityScan skips recompute on a no-op tick; centralityCount unchanged")
    func scanSkipsOnNoOpTick() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorGraphSubstrate()

            // Set up two drawers + a tunnel so the first scan produces non-empty scores
            // (non-empty scores are required for the skip-path to engage on the second tick).
            let d1 = await fake.addDrawer(id: "d1")
            let d2 = await fake.addDrawer(id: "d2")
            await fake.addTunnel(from: d1.id, to: d2.id)

            // First scan: computes centrality, saves sig and scores.
            try await AutonomicGovernor.graphCentralityScan(substrate: fake.substrate, now: t0)
            let sigAfterFirstScan = await fake.meta(key: NeuronKitManifestKey.centralityCount)
            let loadsAfterFirstScan = await fake.drawerLoadCount
            let writesAfterFirstScan = await fake.metadataWriteCount
            let cacheAfterFirstScan = try #require(await fake.graphCache)

            // Second scan: nothing changed — signature must be identical, skip path fires.
            // The centralityCount meta key must remain at the same value (skip path does NOT
            // call setMeta; re-reading produces the same string set by the first scan).
            try await AutonomicGovernor.graphCentralityScan(
                substrate: fake.substrate, now: t0.addingTimeInterval(1))
            let sigAfterSecondScan = await fake.meta(key: NeuronKitManifestKey.centralityCount)

            #expect(sigAfterSecondScan == sigAfterFirstScan,
                "centralityCount must be unchanged on a no-op tick (skip path does not update the key)")
            #expect(await fake.drawerLoadCount == loadsAfterFirstScan,
                "a no-op tick must skip the full input load")
            #expect(await fake.metadataWriteCount == writesAfterFirstScan,
                "the cached path must not rewrite the scores or signature")
            let cacheAfterSecondScan = try #require(await fake.graphCache)
            #expect(cacheAfterSecondScan !== cacheAfterFirstScan,
                "the cached path must re-register the decoded scores")
        }
    }
}

// MARK: - §3: watermark is read before the inputs load
//
// Both duties must store the composite signature they read BEFORE loading their
// inputs. A write that lands during the load is then absent from the stored
// watermark, so the next cadence sees a mismatch and recomputes. A signature
// re-read after compute would record that write as seen while its row never
// reached the scores, and the next cadence would skip it.
//
// `afterInputsLoaded` lands the write inside that window, deterministically.

/// Counts snapshot-handler invocations across the duty's async boundary.
private actor HandlerCounter {
    private(set) var count = 0
    func bump() { count += 1 }
}

@Suite("Governor watermark order — signature stored before the load (§3)", .serialized)
struct GovernorWatermarkOrderTests {

    /// Decode the centrality scores the duty persisted on its last compute.
    private func persistedScores(_ fake: FakeGovernorGraphSubstrate) async throws -> [String: Float] {
        let json = await fake.meta(key: NeuronKitManifestKey.centralityScores)
        let data = try #require(json?.data(using: .utf8))
        return try JSONDecoder().decode([String: Float].self, from: data)
    }

    @Test("centrality: a write landing after the load is recomputed on the next cadence")
    func centralityRecomputesWriteLandingAfterLoad() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorGraphSubstrate()
            let d1 = await fake.addDrawer(id: "d1")
            let d2 = await fake.addDrawer(id: "d2")
            let d3 = await fake.addDrawer(id: "d3")
            await fake.addTunnel(from: d1.id, to: d2.id)

            // Scan 1: baseline scores over the single edge d1-d2.
            try await AutonomicGovernor.graphCentralityScan(substrate: fake.substrate, now: t0)

            // Change the fake inputs so scan 2 recomputes: a path d1-d2-d3.
            await fake.addTunnel(from: d2.id, to: d3.id)

            // Scan 2 loads the path, then a write d1-d3 lands before the watermark store.
            // The scores from scan 2 do not contain d1-d3.
            try await AutonomicGovernor.graphCentralityScanImpl(
                substrate: fake.substrate, now: t0.addingTimeInterval(1),
                afterInputsLoaded: {
                    await fake.addTunnel(from: d1.id, to: d3.id)
                })
            let scoresAfterScan2 = try await persistedScores(fake)

            // Scan 3: no further write. The d1-d3 write is not in the stored watermark,
            // so the duty must recompute and fold it into the scores.
            try await AutonomicGovernor.graphCentralityScan(
                substrate: fake.substrate, now: t0.addingTimeInterval(2))
            let scoresAfterScan3 = try await persistedScores(fake)

            #expect(scoresAfterScan3 != scoresAfterScan2,
                "scan 3 must recompute after scan 2 loaded before the d1-d3 write; a skip leaves the path-only scores stale")
        }
    }

    @Test("topology: a write landing after the load is recomputed on the next cadence")
    func topologyRecomputesWriteLandingAfterLoad() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorGraphSubstrate()
            let d1 = await fake.addDrawer(id: "d1")
            let d2 = await fake.addDrawer(id: "d2")
            let d3 = await fake.addDrawer(id: "d3")
            await fake.addTunnel(from: d1.id, to: d2.id)
            let counter = HandlerCounter()

            // Duty 1: no previous fingerprint, so it always computes.
            let first = try await AutonomicGovernor.topologySnapshotDuty(
                substrate: fake.substrate, now: t0,
                handler: { _, _, _, _ in await counter.bump() })

            // Change the fake inputs, then duty 2 loads the path and a write d1-d3 lands
            // before the watermark store.
            await fake.addTunnel(from: d2.id, to: d3.id)
            let second = try await AutonomicGovernor.topologySnapshotDutyImpl(
                substrate: fake.substrate, now: t0.addingTimeInterval(1),
                previousFingerprint: first.fingerprint,
                afterInputsLoaded: {
                    await fake.addTunnel(from: d1.id, to: d3.id)
                },
                handler: { _, _, _, _ in await counter.bump() }).token
            let countAfterDuty2 = await counter.count

            // Duty 3: no further write. It must recompute, so the handler fires.
            _ = try await AutonomicGovernor.topologySnapshotDuty(
                substrate: fake.substrate, now: t0.addingTimeInterval(2),
                previousFingerprint: second.fingerprint,
                handler: { _, _, _, _ in await counter.bump() })
            let countAfterDuty3 = await counter.count

            #expect(countAfterDuty3 == countAfterDuty2 + 1,
                "duty 3 must recompute (handler fires) because the d1-d3 write was not covered by duty 2's watermark")
        }
    }
}
