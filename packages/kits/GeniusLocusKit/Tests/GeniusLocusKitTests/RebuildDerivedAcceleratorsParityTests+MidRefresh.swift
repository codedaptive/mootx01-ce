// RebuildDerivedAcceleratorsParityTests+MidRefresh.swift
// RebuildDerivedAcceleratorsParityTests: state changes while a parked refresh is in flight (suite declared in RebuildDerivedAcceleratorsParityTests.swift).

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
    /// Asserts that a finished rebuild task failed with `.estateQuiesced` naming `handle`.
    private func expectQuiescedOutcome(_ outcome: Result<Void, any Error>, from handle: EstateHandle) {
        guard case .failure(let error) = outcome else {
            Issue.record("expected .estateQuiesced(\(handle.estateUUID)), but the rebuild succeeded")
            return
        }
        if case .estateQuiesced(let uuid)? = error as? GeniusLocusKitError {
            #expect(uuid == handle.estateUUID, "estateQuiesced UUID mismatch")
        } else {
            Issue.record("expected .estateQuiesced(\(handle.estateUUID)), got \(error)")
        }
    }

    /// Asserts that a finished rebuild task failed with `.estateNotOpen` naming `handle`.
    /// A `CancellationError` or any other error fails the check.
    private func expectNotOpenOutcome(_ outcome: Result<Void, any Error>, from handle: EstateHandle) {
        guard case .failure(let error) = outcome else {
            Issue.record("expected .estateNotOpen(\(handle.estateUUID)), but the rebuild succeeded")
            return
        }
        if case .estateNotOpen(let uuid)? = error as? GeniusLocusKitError {
            #expect(uuid == handle.estateUUID, "estateNotOpen UUID mismatch")
        } else {
            Issue.record("expected .estateNotOpen(\(handle.estateUUID)), got \(error)")
        }
    }

    /// Opens an estate whose storage parks its first refresh at the audit replay.
    /// Two drawers are filed before the gate is armed, so the parked refresh folds
    /// a non-empty log.
    private func openParkedEstate() async throws -> ParkedEstate {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "rebuild-parity")
        let storage = makeStorage()
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.now)
        let gate = RefreshGate()
        let handle = try await kit.open(storage: ParkingStorage(wrapping: storage, gate: gate), owner: owner, now: Self.now)
        try await fileTwoDrawers(kit, handle)
        gate.arm()
        return ParkedEstate(kit: kit, handle: handle, gate: gate, storage: storage)
    }

    /// Starts a rebuild in its own task and returns once the refresh has parked.
    private func startRebuild(_ estate: ParkedEstate) async -> Task<Void, any Error> {
        let kit = estate.kit, handle = estate.handle, now = Self.now
        let rebuild = Task { try await kit.rebuildDerivedAccelerators(for: handle, now: now) }
        await estate.gate.waitForArrival()
        return rebuild
    }

    // MARK: - Mid-refresh state changes

    /// Drain-style `.draining`, set while the refresh is suspended, is refused when
    /// the refresh ends.
    @Test("Draining during refresh raises estateQuiesced")
    func drainingDuringRefreshRaisesEstateQuiesced() async throws {
        let estate = try await openParkedEstate()
        let rebuild = await startRebuild(estate)

        await estate.kit.forceMountState(.draining, for: estate.handle)
        estate.gate.release()
        expectQuiescedOutcome(await rebuild.result, from: estate.handle)
    }

    /// `quiesce` while the refresh is suspended is refused when the refresh ends.
    @Test("Quiesce during refresh raises estateQuiesced")
    func quiesceDuringRefreshRaisesEstateQuiesced() async throws {
        let estate = try await openParkedEstate()
        let rebuild = await startRebuild(estate)

        try await estate.kit.quiesce(estate.handle)
        estate.gate.release()
        expectQuiescedOutcome(await rebuild.result, from: estate.handle)
    }

    /// `close` during the refresh ends the wait with `estateNotOpen`, not a bare
    /// `CancellationError`. `close` cancels the parked refresh, which releases the gate.
    @Test("Close during refresh raises estateNotOpen")
    func closeDuringRefreshRaisesEstateNotOpen() async throws {
        let estate = try await openParkedEstate()
        let rebuild = await startRebuild(estate)

        try await estate.kit.close(estate.handle)
        estate.gate.release()
        expectNotOpenOutcome(await rebuild.result, from: estate.handle)
    }

    /// A matrix worker replaced while the refresh runs makes the rebuild refuse with
    /// `estateNotOpen`: the refresh belongs to a worker that is no longer the handle's.
    @Test("Replaced worker during refresh raises estateNotOpen")
    func replacedWorkerDuringRefreshRaisesEstateNotOpen() async throws {
        let estate = try await openParkedEstate()
        let rebuild = await startRebuild(estate)

        await estate.kit.replaceMatrixWorker(for: estate.handle, storage: estate.storage)
        estate.gate.release()
        expectNotOpenOutcome(await rebuild.result, from: estate.handle)
    }

    /// Models the window in `EstateMaintenance.rebuildAfterPhysicalRemoval`, which
    /// closes the handle's matrix worker and only then clears its registry entry. The
    /// suspension between those two steps lets a rebuild observe a closed worker that
    /// is still registered, while the estate stays mounted and its storage is retained.
    /// The contract is `estateNotOpen` naming the handle, not the raw
    /// `CancellationError` that a closed worker throws from `request`.
    @Test("Closed registered worker raises estateNotOpen")
    func closedRegisteredWorkerRaisesEstateNotOpen() async throws {
        let (kit, handle, _) = try await openKit()
        let worker = try await kit.matrixWorker(for: handle)
        await worker.close()
        let registered = await kit.matrixRefreshWorkers[handle]
        #expect(registered === worker, "setup: the closed worker must still be registered")

        do {
            try await kit.rebuildDerivedAccelerators(for: handle, now: Self.now)
            Issue.record("expected .estateNotOpen(\(handle.estateUUID)), but the rebuild succeeded")
        } catch {
            expectNotOpenOutcome(.failure(error), from: handle)
        }
    }

    enum MatrixRefreshEntry {
        case requestMatrixRefresh, runTrainingTick, runTemporalCausalityFold, rebuildDerivedAccelerators
    }

    @Test("Matrix refresh maps worker refusals", arguments: [
        (MatrixRefreshEntry.requestMatrixRefresh, false, "requestMatrixRefresh", "matrix refresh cancelled"),
        (.runTrainingTick, false, "runTrainingTick", "matrix refresh cancelled"),
        (.runTemporalCausalityFold, false, "runTemporalCausalityFold", "matrix refresh cancelled"),
        (.rebuildDerivedAccelerators, true, "rebuildDerivedAccelerators", "matrix publication conflict"),
        (.runTemporalCausalityFold, true, "runTemporalCausalityFold", "matrix publication conflict"),
    ])
    func requestMatrixRefreshMapsWorkerRefusals(
        _ row: (entry: MatrixRefreshEntry, trainingInFlight: Bool, verb: String, reason: String)
    ) async throws {
        let (kit, handle, _) = try await openKit()
        let gate = RefreshGate()
        defer { gate.release() }
        let worker = try await kit.matrixWorker(for: handle)
        if row.trainingInFlight {
            try await kit.rebuildDerivedAccelerators(for: handle, now: Self.now)
            gate.arm()
            let disposition = try await worker.request(now: Self.now, frozen: false, limits: .init(), trainingOnly: true) { _ in
                await gate.parkIfArmed()
            }
            try #require(disposition == .queued)
            await gate.waitForArrival()
        } else {
            await worker.close()
        }

        do {
            switch row.entry {
            case .requestMatrixRefresh:
                try await kit.requestMatrixRefresh(handle, now: Self.now)
            case .runTrainingTick:
                _ = try await kit.runTrainingTick(handle, now: Self.now)
            case .runTemporalCausalityFold:
                try await kit.runTemporalCausalityFold(handle, now: Self.now)
            case .rebuildDerivedAccelerators:
                try await kit.rebuildDerivedAccelerators(for: handle, now: Self.now)
            }
            Issue.record("expected underlyingEstateFailure, but matrix refresh succeeded")
        } catch VerbError.underlyingEstateFailure(let verb, let reason) {
            #expect(verb == row.verb)
            #expect(reason == row.reason)
        } catch {
            Issue.record("expected underlyingEstateFailure, got \(error)")
        }
    }
}

/// A state the public surface cannot reach directly: writes one actor-isolated
/// property and nothing else.
fileprivate extension GeniusLocusKit {
    /// Swaps in a fresh matrix worker for `handle` without closing the current one,
    /// so a refresh already running on the old worker is no longer the handle's.
    func replaceMatrixWorker(for handle: EstateHandle, storage: any Storage) {
        matrixRefreshWorkers[handle] = MatrixRefreshWorker(storage: storage, estateID: handle.estateUUID)
    }
}
