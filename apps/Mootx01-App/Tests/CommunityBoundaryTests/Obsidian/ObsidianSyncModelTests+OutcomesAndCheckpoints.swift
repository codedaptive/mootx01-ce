// Kept over 150 lines: one suite's tests of Obsidian sync outcomes and checkpoints across statuses; test files here are split only past 300 lines.
import Foundation
import MootCommunityUI
import Testing

extension ObsidianSyncModelTests {

    // MARK: - Behavior 7: Disable does not claim data removed unless daemon reports it (requirement 7)

    @Test("disabledAndRemoved report is surfaced only when daemon explicitly reports removal")
    func disableAndRemovedReportFromDaemon() async throws {
        let fake = FakeObsidianPort(disablementReport: .disabledAndRemoved)
        let model = ObsidianSyncModel(port: fake)

        await model.disableSync()

        let report = try #require(model.lastDisablementReport)
        #expect(report == .disabledAndRemoved)
    }

    @Test("settings remain truthful: disablement report persists across status reload")
    func settingsTruthfulAfterStatusReload() async throws {
        let fake = FakeObsidianPort(
            status: .idle(checkpoint: nil),
            disablementReport: .disabledOnly
        )
        let model = ObsidianSyncModel(port: fake)

        await model.disableSync()
        // Simulate reconnect / status refresh.
        await model.loadStatus()

        // The disablement report must be preserved — not cleared on reload.
        let report = try #require(model.lastDisablementReport)
        #expect(report == .disabledOnly,
                "Disablement report must survive a status reload (state persistence)")
    }

    // MARK: - Non-success outcome surfacing

    // The views cannot be directly tested in this harness (no SwiftUI runtime).
    // These tests verify the model exposes outcome fields in the form the views
    // consume and that user-visible reason strings are derivable (non-nil).

    @Test("FIX 1: enable refusal exposed in lastEnableOutcome with reason")
    func enableRefusalExposedForView() async throws {
        let fake = FakeObsidianPort(
            status: .blocked(reason: "daemon-offline"),
            enableOutcome: .refused(reason: "daemon-not-reachable")
        )
        let model = ObsidianSyncModel(port: fake)
        await model.loadStatus()

        await model.enableSync()

        let outcome = try #require(model.lastEnableOutcome)
        if case .refused(let reason) = outcome {
            #expect(!reason.isEmpty)
            #expect(reason == "daemon-not-reachable")
        } else {
            Issue.record("Expected .refused enable outcome, got \(outcome)")
        }
        // Structural guard: status must not advance on refusal.
        #expect(model.syncStatus == .blocked(reason: "daemon-offline"))
    }

    @Test("FIX 1: enable failure exposed in lastEnableOutcome with reason")
    func enableFailureExposedForView() async throws {
        let fake = FakeObsidianPort(
            enableOutcome: .failed(reason: "system-error")
        )
        let model = ObsidianSyncModel(port: fake)

        await model.enableSync()

        let outcome = try #require(model.lastEnableOutcome)
        if case .failed(let reason) = outcome {
            #expect(!reason.isEmpty)
            #expect(reason == "system-error")
        } else {
            Issue.record("Expected .failed enable outcome, got \(outcome)")
        }
    }

    @Test("FIX 1: retry failure exposed in lastRetryOutcome with reason")
    func retryFailureExposedForView() async throws {
        let fake = FakeObsidianPort(
            retryOutcome: .failed(reason: "connection-lost")
        )
        let model = ObsidianSyncModel(port: fake)

        await model.retrySync()

        let outcome = try #require(model.lastRetryOutcome)
        if case .failed(let reason) = outcome {
            #expect(!reason.isEmpty)
            #expect(reason == "connection-lost")
        } else {
            Issue.record("Expected .failed retry outcome, got \(outcome)")
        }
    }

    // MARK: - Checkpoint losslessness — checkpoint survives non-idle statuses

    @Test("FIX 5: checkpoint survives .interrupted status — lastCheckpoint is non-nil")
    func checkpointSurvivesInterruptedStatus() async throws {
        // The checkpoint comes from loadLastCheckpoint(), not the status payload, so it survives non-idle statuses.
        let cp = ObsidianFakes.checkpoint(timestamp: ObsidianFakes.epoch, recordCount: 77)
        let fake = FakeObsidianPort(
            status: .interrupted(reason: "network-lost", retryable: true),
            lastCheckpoint: cp
        )
        let model = ObsidianSyncModel(port: fake)

        await model.loadStatus()

        // Status must be .interrupted — the checkpoint must not have changed it.
        #expect(model.syncStatus == .interrupted(reason: "network-lost", retryable: true))
        // lastCheckpoint must be non-nil even though status is not .idle.
        let checkpoint = try #require(
            model.lastCheckpoint,
            "lastCheckpoint must be non-nil when port returns a checkpoint and status is .interrupted"
        )
        #expect(checkpoint.recordCount == 77)
        #expect(checkpoint.timestamp == ObsidianFakes.epoch)
        let log = await fake.callLog
        #expect(log.contains("loadLastCheckpoint"),
                "port.loadLastCheckpoint() must be called during loadStatus()")
    }

    @Test("FIX 5: checkpoint survives .waiting status")
    func checkpointSurvivesWaitingStatus() async throws {
        let cp = ObsidianFakes.checkpoint(recordCount: 55)
        let fake = FakeObsidianPort(
            status: .waiting(until: ObsidianFakes.epoch),
            lastCheckpoint: cp
        )
        let model = ObsidianSyncModel(port: fake)

        await model.loadStatus()

        #expect(model.syncStatus == .waiting(until: ObsidianFakes.epoch))
        let checkpoint = try #require(model.lastCheckpoint)
        #expect(checkpoint.recordCount == 55)
    }

    @Test("FIX 5: checkpoint survives .paused status")
    func checkpointSurvivesPausedStatus() async throws {
        let cp = ObsidianFakes.checkpoint(recordCount: 100)
        let fake = FakeObsidianPort(
            status: .paused,
            lastCheckpoint: cp
        )
        let model = ObsidianSyncModel(port: fake)

        await model.loadStatus()

        #expect(model.syncStatus == .paused)
        let checkpoint = try #require(model.lastCheckpoint)
        #expect(checkpoint.recordCount == 100)
    }

    @Test("FIX 5: checkpoint survives .synchronizing status")
    func checkpointSurvivestSynchronizingStatus() async throws {
        let cp = ObsidianFakes.checkpoint(recordCount: 30)
        let fake = FakeObsidianPort(
            status: .synchronizing(progress: ObsidianFakes.progress(pending: 5, total: 50)),
            lastCheckpoint: cp
        )
        let model = ObsidianSyncModel(port: fake)

        await model.loadStatus()

        if case .synchronizing = model.syncStatus {} else {
            Issue.record("Expected .synchronizing status")
        }
        let checkpoint = try #require(model.lastCheckpoint)
        #expect(checkpoint.recordCount == 30)
    }

    @Test("FIX 5: lastCheckpoint is nil when port returns nil (first-run case)")
    func checkpointNilOnFirstRun() async {
        let fake = FakeObsidianPort(
            status: .idle(checkpoint: nil),
            lastCheckpoint: nil  // Explicit nil — no prior checkpoint exists.
        )
        let model = ObsidianSyncModel(port: fake)

        await model.loadStatus()

        // nil is the honest state when no checkpoint exists — the model must not
        // synthesise a checkpoint.
        #expect(model.lastCheckpoint == nil,
                "lastCheckpoint must be nil when port returns nil")
    }

    @Test("revoked access surfaces needsRenewal in authorization state")
    func revokedAccessNeedsRenewal() async throws {
        let url = ObsidianFakes.vaultURL
        let fake = FakeObsidianPort(
            status: .blocked(reason: "authorization-revoked"),
            authState: .needsRenewal(
                vaultURL: url,
                displayName: "Revoked Vault",
                reason: "authorization-revoked"
            )
        )
        let model = ObsidianSyncModel(port: fake)

        await model.loadStatus()
        await model.loadAuthorizationState()

        // Both states must reflect the revoked condition accurately.
        #expect(model.syncStatus == .blocked(reason: "authorization-revoked"))
        let authState = try #require(model.authorizationState)
        if case .needsRenewal(_, _, let reason) = authState {
            #expect(reason == "authorization-revoked")
        } else {
            Issue.record("Expected .needsRenewal for revoked authorization")
        }
    }
}
