// RebuildDerivedAcceleratorsParityTests+OwnNow.swift
// RebuildDerivedAcceleratorsParityTests: an explicit rebuild joining a held refresh installs its own now (suite declared in RebuildDerivedAcceleratorsParityTests.swift).

import Testing
import Foundation
import EngramLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit
@testable import SynapseKit

extension RebuildDerivedAcceleratorsParityTests {
    /// The later clock: 60 days after `now`. The own-now twin rebuilds at this value
    /// while a refresh stamped with `now` is still running.
    private static let t2 = Date(timeIntervalSince1970: 1_795_184_000)

    /// Opens an estate that parks its first refresh at the audit replay, with the fixed
    /// audit contributions in place of captures. A capture stamps its audit rows with
    /// the wall clock, and the own-now expectations need fixed clocks. The contributions
    /// are written to the inner storage before the gate is armed.
    private func openParkedEstateOnFixedAudit() async throws -> ParkedEstate {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "rebuild-parity")
        let storage = makeStorage()
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.now)
        let gate = RefreshGate()
        let handle = try await kit.open(storage: ParkingStorage(wrapping: storage, gate: gate), owner: owner, now: Self.now)
        try await storage.auditLog.appendBatch(Self.fixedAuditContributions(estate: handle.estateUUID))
        gate.arm()
        return ParkedEstate(kit: kit, handle: handle, gate: gate, storage: storage)
    }

    // MARK: - Own-now (S106)

    /// Own-now twin. A normal storage-backed refresh stamped at t1 is held at its audit
    /// read. An explicit rebuild at t2 then joins that pass. The test waits until the
    /// rebuild's own request has coalesced with the held pass, releases the pass, and
    /// checks the installed tier: it must carry t2's stamp, and its decayed C and T must
    /// be the t2 projections of the fixture.
    @Test("Explicit rebuild joining a held t1 pass installs the t2 stamp and decayed C and T")
    func explicitRebuildJoiningHeldPassInstallsOwnNow() async throws {
        let estate = try await openParkedEstateOnFixedAudit()
        let kit = estate.kit, handle = estate.handle

        // Step 1. The t1 refresh is a normal request, and it parks at its first audit read.
        try await kit.requestMatrixRefresh(handle, now: Self.now)
        await estate.gate.waitForArrival()
        let worker = try await kit.matrixWorker(for: handle)

        // Step 2. The t2 rebuild must join the held pass. The observer reports the `now`
        // of each request that coalesces. The stream also ends when the rebuild finishes
        // early, so a rebuild that never coalesces cannot hang the test.
        let (coalesced, coalescedContinuation) = AsyncStream<Date>.makeStream()
        await worker.setCoalesceObserver({ date in _ = coalescedContinuation.yield(date) })
        let rebuild = Task { try await kit.rebuildDerivedAccelerators(for: handle, now: Self.t2) }
        Task {
            _ = await rebuild.result
            coalescedContinuation.finish()
        }
        var observedNow: Date?
        for await date in coalesced {
            observedNow = date
            break
        }
        #expect(observedNow == Self.t2, "the rebuild's own request must coalesce with the held t1 pass")

        // Step 3. Release the held pass, then await the rebuild.
        estate.gate.release()
        try await rebuild.value

        // Step 4. The installed tier carries t2's stamp, and one worker served both requests.
        let installedTier = await kit.matrixTiers[handle]
        let installed = try #require(installedTier, "the rebuild must install a tier")
        #expect(installed.decayedAsOfMs == 1_795_184_000_000, "the installed stamp must be the rebuild's own now")
        let registeredWorker = await kit.matrixRefreshWorkers[handle]
        #expect(registeredWorker === worker, "both requests must go to one worker")
        Self.expectCells(installed.coOccurrenceDecayed.values, expected: Self.expectedCoOccurrenceAtT2, "C")
        Self.expectCells(installed.temporalCausalityDecayed.values, expected: Self.expectedTemporalAtT2, "T")
    }

    /// The t2 projection of `fixedAuditContributions`, worked out by hand.
    ///
    /// An O cell weights its bundle by 2^(-age/60 d), with age taken from the bundle's
    /// capture clock. A T cell weights its pair by 2^(-age/30 d), with age taken from
    /// the newer entry. Moving the clock from t1 to t2 adds 60 days, so every cell
    /// halves (O) or quarters (T). Bundle A sits 60 s before t1, which adds the factors
    /// 2^(-1/86400) to its O cells and 2^(-1/43200) to its T cells.
    ///
    /// C has 12 cells. Six come from bundle A: 0.5 * 2^(-1/86400). Six come from
    /// bundle B: 0.5. T has 28 cells. Six pairs have bundle A as their newer entry:
    /// 0.25 * 2^(-1/43200). The other 22 have bundle B as their newer entry: 0.25.
    private static let expectedCoOccurrenceAtT2: [Double] =
        Array(repeating: 0.4999959887476842, count: 6) + Array(repeating: 0.5, count: 6)
    private static let expectedTemporalAtT2: [Double] =
        Array(repeating: 0.24999598876377435, count: 6) + Array(repeating: 0.25, count: 22)

    /// Two capture bundles with fixed row IDs, fixed clocks and fixed field values.
    /// Bundle A's clock is 60 s before t1, and bundle B's is at t1. Each bundle has four
    /// fields (adjective, operational, provenance, lattice anchor). Each bundle therefore
    /// gives six O pairs, and the eight T entries give 28 T pairs. Every value is
    /// distinct, so no two pairs share a key.
    private static func fixedAuditContributions(estate: UUID) -> [AuditEvent] {
        let bundleA = AuditEvent(
            eventID: UUID(uuidString: "00000000-0000-4000-8000-0000000000A2")!,
            estateUuid: estate,
            rowId: UUID(uuidString: "00000000-0000-4000-8000-0000000000A1")!,
            hlc: HLC(physicalTime: 1_789_999_940_000, logicalCount: 0, nodeID: 1),
            verb: "capture",
            beforeBitmaps: nil,
            afterBitmaps: (adjective: 0b0011, operational: 0b0101, provenance: 0b1001),
            beforeLatticeAnchor: nil,
            afterLatticeAnchor: SubstrateTypes.LatticeAnchor(udcCode: 101),
            actor: "capture")
        let bundleB = AuditEvent(
            eventID: UUID(uuidString: "00000000-0000-4000-8000-0000000000B2")!,
            estateUuid: estate,
            rowId: UUID(uuidString: "00000000-0000-4000-8000-0000000000B1")!,
            hlc: HLC(physicalTime: 1_790_000_000_000, logicalCount: 0, nodeID: 1),
            verb: "capture",
            beforeBitmaps: nil,
            afterBitmaps: (adjective: 0b0110, operational: 0b1010, provenance: 0b1100),
            beforeLatticeAnchor: nil,
            afterLatticeAnchor: SubstrateTypes.LatticeAnchor(udcCode: 202),
            actor: "capture")
        return [bundleA, bundleB]
    }

    /// Checks that `actual` holds exactly the `expected` cells, as a multiset of values.
    /// Both sides are sorted and compared within 1e-12, so the check needs no key
    /// construction and cannot pass on an empty map.
    private static func expectCells(_ actual: some Collection<Double>, expected: [Double], _ label: String) {
        let got = actual.sorted()
        let want = expected.sorted()
        #expect(got.count == want.count, "\(label): expected \(want.count) decayed cells, got \(got.count)")
        guard got.count == want.count else { return }
        for (value, target) in zip(got, want) {
            #expect(abs(value - target) < 1e-12, "\(label): cell \(value) != expected \(target)")
        }
    }
}
