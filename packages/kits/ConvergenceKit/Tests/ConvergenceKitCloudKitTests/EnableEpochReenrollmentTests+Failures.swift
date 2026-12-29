// EnableEpochReenrollmentTests+Failures.swift
//
// EnableEpochReenrollmentTests where enable fails: a remint that fails (before
// any entry, and after one entry), and a slot claim that is exhausted or hits a
// transport failure. A failed enable leaves the old identity persisted and
// re-mints nothing; the next enable detects the supersession again.
//
// EpochReenrollFaultStorage fails only the transactional `_ck_outbox` deletes that
// `OutboxStore.remintAll` makes; setup writes and every other read pass through.

import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
import Testing
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

// MARK: - Failures

extension EnableEpochReenrollmentTests {

    @Test("a remint that fails leaves the old identity persisted; the next enable detects the supersession and re-mints")
    func remintFailureKeepsOldIdentityAndRetryRemints() async throws {
        let base = try await TwoEstateFixture.makeStorage()
        let cloud = CloudZoneFake()
        let claimed = try await claimFirstSlot(cloud, storage: base)
        let seeded = try await appendPendingRows(base, count: 3, nodeID: Int32(claimed.slot))
        await seedSlot(cloud, slot: claimed.slot, owner: claimed.deviceUUID, epoch: claimed.epoch + 1)

        let faulting = EpochReenrollFaultStorage(base: base)
        await faulting.faults.arm(passingDeletes: 0)
        let attempt = await freshEngine(cloud)
        var failure: (any Error)?
        do {
            try await attempt.stateActor.enable(manifest: epochManifest, storage: faulting)
        } catch {
            failure = error
        }
        await attempt.stateActor.detachDrainDebouncer()
        try await attempt.disable()

        #expect(failure != nil, "a remint that fails must fail enable")
        let isEnabled = await attempt.stateActor.isEnabled
        #expect(!isEnabled, "the engine is not enabled after a failed remint")
        #expect(try await storedIdentity(base) == claimed,
                "the old identity stays persisted, so the next enable re-detects the supersession")
        #expect(Set(try await pendingEntries(base).map(\.id)) == Set(seeded.map(\.id)),
                "the failed attempt re-mints nothing")
        let pushedAtFailure = await cloud.dataModifyCallCount
        #expect(pushedAtFailure == 0, "a failed enable pushes nothing")

        let retry = await freshEngine(cloud)
        try await enableDetached(retry, storage: base)
        let remintedOnRetry = try await pendingEntries(base)
        #expect(Set(remintedOnRetry.map(\.id)).isDisjoint(with: Set(seeded.map(\.id))),
                "the retry re-mints every entry under a new id")
        #expect(try await storedIdentity(base)?.epoch == claimed.epoch + 1,
                "the retry persists the superseding epoch")
        try await retry.disable()
    }

    @Test("a remint that fails after one entry is re-minted keeps every entry and the old identity; the retry re-mints all")
    func partialRemintFailureRetryRemintsEveryEntry() async throws {
        let base = try await TwoEstateFixture.makeStorage()
        let cloud = CloudZoneFake()
        let claimed = try await claimFirstSlot(cloud, storage: base)
        let seeded = try await appendPendingRows(base, count: 3, nodeID: Int32(claimed.slot))
        await seedSlot(cloud, slot: claimed.slot, owner: claimed.deviceUUID, epoch: claimed.epoch + 1)

        // The first transactional delete succeeds, so the remint is partly applied
        // before the second entry's delete fails.
        let faulting = EpochReenrollFaultStorage(base: base)
        await faulting.faults.arm(passingDeletes: 1)
        let attempt = await freshEngine(cloud)
        var failure: (any Error)?
        do {
            try await attempt.stateActor.enable(manifest: epochManifest, storage: faulting)
        } catch {
            failure = error
        }
        await attempt.stateActor.detachDrainDebouncer()
        try await attempt.disable()

        #expect(failure != nil, "a remint that fails part way must fail enable")
        #expect(try await storedIdentity(base) == claimed,
                "the old identity stays persisted after a part-way remint failure")
        let partlyRemintedRows = try await pendingEntries(base).map(\.rowKey)
        #expect(Set(partlyRemintedRows) == Set(seeded.map(\.rowKey)),
                "a part-way failure neither loses nor duplicates a pending row")

        let retry = await freshEngine(cloud)
        try await enableDetached(retry, storage: base)
        let remintedOnRetry = try await pendingEntries(base)
        #expect(remintedOnRetry.count == seeded.count, "the retry keeps the entry count")
        #expect(Set(remintedOnRetry.map(\.id)).isDisjoint(with: Set(seeded.map(\.id))),
                "the retry re-mints every entry, including the one the failed attempt re-minted")
        #expect(try await storedIdentity(base)?.epoch == claimed.epoch + 1,
                "the retry persists the superseding epoch")
        try await retry.disable()
    }

    @Test("slot claim exhausted at enable: slotExhausted surfaces, nothing is enabled, and nothing is re-minted")
    func claimExhaustionSurfacesSlotExhausted() async throws {
        let storage = try await TwoEstateFixture.makeStorage()
        let cloud = CloudZoneFake()
        let claimed = try await claimFirstSlot(cloud, storage: storage)
        let seeded = try await appendPendingRows(storage, count: 1, nodeID: Int32(claimed.slot))
        for slot in 1...15 {
            await seedSlot(cloud, slot: slot, owner: UUID(), epoch: 1)
        }

        let attempt = await freshEngine(cloud)
        var caught: SyncError?
        do {
            try await attempt.stateActor.enable(manifest: epochManifest, storage: storage)
        } catch let error as SyncError {
            caught = error
        } catch {
            Issue.record("expected a SyncError, got \(error)")
        }
        await attempt.stateActor.detachDrainDebouncer()
        try await attempt.disable()

        guard case .slotExhausted(let activeCount) = caught else {
            Issue.record("expected slotExhausted, got \(String(describing: caught))")
            return
        }
        #expect(activeCount > 0, "slotExhausted reports the occupied registry")
        let isEnabled = await attempt.stateActor.isEnabled
        #expect(!isEnabled, "no silent enable after a failed claim")
        #expect(try await storedIdentity(storage) == claimed, "the stored identity is unchanged")
        #expect(try await pendingEntries(storage).map(\.id) == seeded.map(\.id), "nothing is re-minted")
    }

    @Test("slot claim transport failure at enable: transportFailure surfaces, nothing is enabled, and nothing is re-minted")
    func claimTransportFailureSurfacesTransportFailure() async throws {
        let storage = try await TwoEstateFixture.makeStorage()
        let cloud = CloudZoneFake()
        let claimed = try await claimFirstSlot(cloud, storage: storage)
        let seeded = try await appendPendingRows(storage, count: 1, nodeID: Int32(claimed.slot))
        await seedSlot(cloud, slot: claimed.slot, owner: claimed.deviceUUID, epoch: claimed.epoch + 1)

        // The claim's registry fetch is the first fetch enable makes.
        let injector = FaultInjector()
        await injector.enqueue(.networkError(detail: "registry fetch"), for: .fetch)
        await cloud.setFaults(injector)

        let attempt = await freshEngine(cloud)
        var caught: SyncError?
        do {
            try await attempt.stateActor.enable(manifest: epochManifest, storage: storage)
        } catch let error as SyncError {
            caught = error
        } catch {
            Issue.record("expected a SyncError, got \(error)")
        }
        await attempt.stateActor.detachDrainDebouncer()
        try await attempt.disable()

        guard case .transportFailure = caught else {
            Issue.record("expected transportFailure, got \(String(describing: caught))")
            return
        }
        let isEnabled = await attempt.stateActor.isEnabled
        #expect(!isEnabled, "no silent enable after a failed claim")
        #expect(try await storedIdentity(storage) == claimed, "the stored identity is unchanged")
        #expect(try await pendingEntries(storage).map(\.id) == seeded.map(\.id), "nothing is re-minted")
    }
}
