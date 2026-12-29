import Testing
import Foundation
@testable import VaultKit

// The resident cycle gate on a real temp vault: exports, stop and the timed ticks wait for an admitted import.
// Over 150 lines: the pause actor and the gate tests that use it stay together in one file.

/// Parks one import while another task attempts an estate export.
private actor ResidentImportPause {
    private var held: CheckedContinuation<Void, Never>?
    private var arrival: CheckedContinuation<Void, Never>?
    private var entered = false
    private var released = false
    private(set) var exportCompletedBeforeRelease = false
    private(set) var completionsBeforeRelease = 0

    /// Suspend the first matching hook call until the independent releaser runs.
    func hold() async {
        guard !entered else { return }
        entered = true
        arrival?.resume()
        arrival = nil
        await withCheckedContinuation { held = $0 }
    }

    /// Wait until the import is parked, rather than racing its task's scheduling.
    func waitUntilHeld() async {
        guard !entered else { return }
        await withCheckedContinuation { arrival = $0 }
    }

    /// Record whether the export returned while the import still owned its cycle.
    func exportCompleted() {
        exportCompletedBeforeRelease = !released
        if !released { completionsBeforeRelease += 1 }
    }

    /// Unpark the import, allowing a gated export to finish without deadlocking.
    func release() {
        released = true
        held?.resume()
        held = nil
    }
}

/// Marks the manual vault check a timed-tick test parks. Timer ticks run in their
/// own tasks, so they never carry the mark.
private enum ManualResidentCheck {
    @TaskLocal static var parks = false
}

/// Parks the first marked import of a timed-tick test until the test releases it.
private actor ResidentCyclePark {
    private var held: CheckedContinuation<Void, Never>?
    private var released = false
    /// Whether a marked import parked; stays true after release.
    private(set) var isHeld = false
    /// Marked checks that returned, so a caller can tell an unparked return apart.
    private(set) var returnedChecks = 0

    /// Suspend the first caller until `release()`; later callers pass straight through.
    func hold() async {
        guard !isHeld, !released else { return }
        isHeld = true
        await withCheckedContinuation { held = $0 }
    }

    /// Count one marked check that returned.
    func checkReturned() {
        returnedChecks += 1
    }

    /// Resume the parked import, if any; no later caller parks.
    func release() {
        released = true
        held?.resume()
        held = nil
    }
}

/// Poll `condition` every 10 ms until it holds or `seconds` pass, then return it.
/// Stops early when the test is cancelled, so its time limit also ends the wait.
private func eventually(within seconds: Int = 30, _ condition: () async -> Bool) async -> Bool {
    let deadline = ContinuousClock.now + .seconds(seconds)
    while ContinuousClock.now < deadline, !Task.isCancelled {
        if await condition() { return true }
        try? await Task.sleep(for: .milliseconds(10))
    }
    return await condition()
}

extension VaultResidentDiskTests {

    /// Race a real resident vault check against an export at each vulnerable import wait.
    /// A separate task releases the import even when the export correctly waits on it.
    private func assertImportExportCycleGate(at stage: VaultResidentService.ImportStage) async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            _ = await service.checkVaultNow()
            try editVaultGateBody(noteURL, to: Self.gateVaultEdit)
            _ = try await captureGateDrawer(kit, handle, body: Self.gateEstateEdit, lineageID: lineageID, now: Date(timeIntervalSince1970: 1_750_000_001))
            let contestedText = readVaultNote(noteURL)
            let pause = ResidentImportPause()
            await service.setImportHook { observed in
                if observed == stage { await pause.hold() }
            }
            let importing = Task { await service.checkVaultNow() }
            await pause.waitUntilHeld()
            let exporting = Task {
                let report = await service.exportEstateNow()
                await pause.exportCompleted()
                return report
            }
            let releaser = Task {
                // Give an ungated export time to finish while the import is parked.
                // This task never awaits the export: that would deadlock a correct gate.
                try? await Task.sleep(for: .seconds(1))
                #expect(await pause.exportCompletedBeforeRelease == false,
                        "Export must not complete while the import is parked")
                #expect(readVaultNote(noteURL) == contestedText,
                        "Export must not overwrite the contested vault edit before import resumes")
                await pause.release()
            }
            let imported = await importing.value
            let exported = await exporting.value
            await releaser.value
            await service.setImportHook(nil)
            #expect(imported.conflictsResolved == 1)
            #expect(exported.conflictsResolved == 0)
            #expect(await pause.exportCompletedBeforeRelease == false)
            let conflicts = await service.pendingConflicts
            #expect(conflicts.count == 1,
                    "Concurrent double change must record exactly one ResidentConflict, never silently discard t2")
            #expect(conflicts.first?.lineageID == lineageID)
            #expect(conflicts.first?.vaultPath == gateNotePath(lineageID: lineageID))
            #expect(conflicts.first?.estateContent == Self.gateDocument(Self.gateEstateEdit))
            #expect(readVaultNote(noteURL).contains(Self.gateEstateEdit))
            #expect(!readVaultNote(noteURL).contains(Self.gateVaultEdit))
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [Self.gateDocument(Self.gateEstateEdit)])
            _ = await service.checkVaultNow()
            _ = await service.exportEstateNow()
            #expect(await service.pendingConflicts == conflicts)
            #expect(readVaultNote(noteURL).contains(Self.gateEstateEdit),
                    "The following cycle must not import old text back or revert the estate edit")
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [Self.gateDocument(Self.gateEstateEdit)])
        }
    }

    /// Reproduce the delta-consumed / lineage-lookup interleaving through the service.
    @Test("Cycle gate: export waits for import before lineage lookup", .timeLimit(.minutes(1)))
    func conflictCycleGateBeforeLineageLookup() async throws {
        try await assertImportExportCycleGate(at: .beforeLineageLookup)
    }

    /// Reproduce an export after the verified re-read but before the import bridge.
    @Test("Cycle gate: export waits for import after the vault re-read", .timeLimit(.minutes(1)))
    func conflictCycleGateAfterVaultReread() async throws {
        try await assertImportExportCycleGate(at: .beforeImport)
    }

    /// Stop must wake queued checks/exports without waiting for the active import.
    @Test("Cycle gate: stop resumes queued cycles while the active import finishes", .timeLimit(.minutes(1)))
    func stopResumesQueuedResidentCycles() async throws {
        try await withResidentGate(now: Self.residentNow) { service, kit, handle, vault in
            let (_, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            try editVaultGateBody(noteURL, to: Self.gateVaultEdit)
            let pause = ResidentImportPause()
            await service.setImportHook { stage in
                if stage == .beforeLineageLookup { await pause.hold() }
            }
            let importing = Task { await service.checkVaultNow() }
            await pause.waitUntilHeld()
            let checking = Task {
                let report = await service.checkVaultNow()
                await pause.exportCompleted()
                return report
            }
            let exporting = Task {
                let report = await service.exportEstateNow()
                await pause.exportCompleted()
                return report
            }
            let bothQueued = await eventually { await service.waitingCycleCount == 2 }
            #expect(bothQueued, "Both callers must queue behind the parked import")
            let releaser = Task {
                // A stop that waited for the admitted cycle never resumes the queued
                // callers, so this bounded wait expires, the expectation fails, and the
                // release below still runs, so the test fails rather than hangs.
                let bothResumed = await eventually { await pause.completionsBeforeRelease == 2 }
                #expect(bothResumed,
                        "Stop must resume both queued callers before the active cycle is released")
                await pause.release()
            }
            await service.stop()
            #expect(await checking.value == ReconcileReport())
            #expect(await exporting.value == ReconcileReport())
            _ = await importing.value
            await releaser.value
            await service.setImportHook(nil)
            #expect(await service.waitingCycleCount == 0)
            #expect(await service.checkVaultNow() == ReconcileReport())
            #expect(await service.exportEstateNow() == ReconcileReport())
        }
    }

    /// Start a manual vault check that parks at `.beforeImport` inside its admitted
    /// cycle while the timed ticks stay live. Each attempt rewrites a screen-rejected
    /// trigger note, so the check has a vault delta that imports nothing. A timed tick
    /// can consume that delta first; the check then returns unparked and the next
    /// attempt rewrites the trigger.
    private func parkManualCheck(
        _ service: VaultResidentService, vault: URL, park: ResidentCyclePark
    ) async throws -> Task<ReconcileReport, Never> {
        await service.setImportHook { stage in
            if stage == .beforeImport, ManualResidentCheck.parks { await park.hold() }
        }
        let trigger = vault.appendingPathComponent("timed-trigger.md")
        var parked: Task<ReconcileReport, Never>?
        for attempt in 1...10 where parked == nil {
            try "---\nexportability: private\n---\nTrigger \(attempt).\n"
                .write(to: trigger, atomically: true, encoding: .utf8)
            let checking = Task {
                let report = await ManualResidentCheck.$parks.withValue(true) {
                    await service.checkVaultNow()
                }
                await park.checkReturned()
                return report
            }
            let settled = await eventually {
                let isHeld = await park.isHeld
                let returned = await park.returnedChecks
                return isHeld || returned == attempt
            }
            try #require(settled, "Setup: the marked vault check must park or return")
            if await park.isHeld { parked = checking }
        }
        return try #require(parked, "Setup: a marked vault check must reach its import")
    }

    /// Both timer loops must enter the cycle gate. With 1 s timers live, a manual check
    /// parked inside its admitted cycle holds the gate while the vault and the estate
    /// both edit the synced note. The watcher tick and the estate tick each queue (each
    /// loop awaits its own call, so it adds at most one waiter), nothing overwrites the
    /// contested vault text while the check is parked, and after release exactly one
    /// ResidentConflict is recorded and the estate version wins on both sides.
    @Test("Cycle gate: timed watcher and estate ticks queue behind a parked import", .timeLimit(.minutes(1)))
    func timedTicksQueueBehindParkedImport() async throws {
        try await withResidentGate(pollIntervalSeconds: 1, estatePollSeconds: 1, now: Self.residentNow) { service, kit, handle, vault in
            let (lineageID, noteURL) = try await seedAndExportGate(kit, handle, service, vault: vault)
            let park = ResidentCyclePark()
            let importing = try await parkManualCheck(service, vault: vault, park: park)
            try editVaultGateBody(noteURL, to: Self.gateVaultEdit)
            _ = try await captureGateDrawer(kit, handle, body: Self.gateEstateEdit, lineageID: lineageID, now: Date(timeIntervalSince1970: 1_750_000_001))
            let contestedText = readVaultNote(noteURL)
            let bothTicksQueued = await eventually { await service.waitingCycleCount == 2 }
            #expect(bothTicksQueued,
                    "The timed watcher tick and the timed estate tick must each queue behind the parked import")
            #expect(readVaultNote(noteURL) == contestedText,
                    "No timed tick may overwrite the contested vault edit while the import is parked")
            #expect(await service.pendingConflicts.isEmpty,
                    "No timed tick may detect the double change while the import is parked")
            await park.release()
            let imported = await importing.value
            #expect(imported.conflictsResolved == 0,
                    "The parked import screened the note before either edit")
            // Manual calls queue FIFO behind both timed ticks, so they return after them.
            _ = await service.checkVaultNow()
            _ = await service.exportEstateNow()
            let conflicts = await service.pendingConflicts
            #expect(conflicts.count == 1,
                    "A double change under live timers must record exactly one ResidentConflict (found \(conflicts.count))")
            #expect(conflicts.first?.lineageID == lineageID)
            #expect(conflicts.first?.vaultPath == gateNotePath(lineageID: lineageID))
            #expect(conflicts.first?.estateContent == Self.gateDocument(Self.gateEstateEdit))
            #expect(readVaultNote(noteURL).contains(Self.gateEstateEdit))
            #expect(!readVaultNote(noteURL).contains(Self.gateVaultEdit))
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [Self.gateDocument(Self.gateEstateEdit)])
            _ = await service.checkVaultNow()
            _ = await service.exportEstateNow()
            #expect(await service.pendingConflicts == conflicts)
            #expect(readVaultNote(noteURL).contains(Self.gateEstateEdit),
                    "A following cycle must not import old text back or revert the estate edit")
            #expect(try await believedGateContents(kit, handle, lineageID: lineageID, now: Self.residentNow) ==
                    [Self.gateDocument(Self.gateEstateEdit)])
            // Hold the gate across stop, so no timed cycle outlives the vault directory.
            let closingPark = ResidentCyclePark()
            let closing = try await parkManualCheck(service, vault: vault, park: closingPark)
            await service.stop()
            await closingPark.release()
            _ = await closing.value
            await service.setImportHook(nil)
        }
    }
}
