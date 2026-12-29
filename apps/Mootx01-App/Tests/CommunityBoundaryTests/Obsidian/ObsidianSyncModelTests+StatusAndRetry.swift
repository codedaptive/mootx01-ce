// Kept over 150 lines: one suite's tests of Obsidian sync status loading and retry; test files here are split only past 300 lines.
import Foundation
import MootCommunityUI
import Testing

extension ObsidianSyncModelTests {

    // MARK: - Behavior 4: Status distinguishes all nine states (requirement 4)

    @Test("loadStatus reflects starting")
    func statusStarting() async {
        let model = ObsidianSyncModel(port: FakeObsidianPort(status: .starting))
        await model.loadStatus()
        #expect(model.syncStatus == .starting)
    }

    @Test("loadStatus reflects scanning")
    func statusScanning() async {
        let model = ObsidianSyncModel(port: FakeObsidianPort(status: .scanning))
        await model.loadStatus()
        #expect(model.syncStatus == .scanning)
    }

    @Test("loadStatus reflects synchronizing with progress")
    func statusSynchronizing() async {
        let progress = ObsidianFakes.progress(pending: 5, total: 20)
        let model = ObsidianSyncModel(
            port: FakeObsidianPort(status: .synchronizing(progress: progress))
        )
        await model.loadStatus()
        #expect(model.syncStatus == .synchronizing(progress: progress))
    }

    @Test("loadStatus reflects idle with checkpoint")
    func statusIdleWithCheckpoint() async {
        let cp = ObsidianFakes.checkpoint()
        let model = ObsidianSyncModel(
            port: FakeObsidianPort(status: .idle(checkpoint: cp))
        )
        await model.loadStatus()
        #expect(model.syncStatus == .idle(checkpoint: cp))
    }

    @Test("loadStatus reflects waiting with scheduled date")
    func statusWaiting() async {
        let model = ObsidianSyncModel(
            port: FakeObsidianPort(status: .waiting(until: ObsidianFakes.epoch))
        )
        await model.loadStatus()
        #expect(model.syncStatus == .waiting(until: ObsidianFakes.epoch))
    }

    @Test("loadStatus reflects paused")
    func statusPaused() async {
        let model = ObsidianSyncModel(port: FakeObsidianPort(status: .paused))
        await model.loadStatus()
        #expect(model.syncStatus == .paused)
    }

    @Test("loadStatus reflects interrupted with retryable flag")
    func statusInterrupted() async {
        let model = ObsidianSyncModel(
            port: FakeObsidianPort(
                status: .interrupted(reason: "network-lost", retryable: true)
            )
        )
        await model.loadStatus()
        #expect(model.syncStatus == .interrupted(reason: "network-lost", retryable: true))
    }

    @Test("loadStatus reflects blocked — not idle (requirement 8)")
    func statusBlocked() async {
        let model = ObsidianSyncModel(
            port: FakeObsidianPort(status: .blocked(reason: "vault-inaccessible"))
        )
        await model.loadStatus()
        #expect(model.syncStatus == .blocked(reason: "vault-inaccessible"))
        // Structural guard: blocked must NOT match idle.
        if case .idle = model.syncStatus {
            Issue.record("Blocked status must never collapse to idle (requirement 8)")
        }
    }

    @Test("loadStatus reflects failed with terminal flag")
    func statusFailed() async {
        let model = ObsidianSyncModel(
            port: FakeObsidianPort(
                status: .failed(reason: "corrupt-vault", retryable: false)
            )
        )
        await model.loadStatus()
        #expect(model.syncStatus == .failed(reason: "corrupt-vault", retryable: false))
    }

    // MARK: - Behavior 6: Retry offered only for retryable conditions (requirement 6)

    @Test("isRetryAvailable is true after loading interrupted+retryable status")
    func retryAvailableForRetryableInterruption() async {
        let model = ObsidianSyncModel(
            port: FakeObsidianPort(
                status: .interrupted(reason: "timeout", retryable: true)
            )
        )
        await model.loadStatus()
        #expect(model.isRetryAvailable == true)
    }

    @Test("isRetryAvailable is false for non-retryable interruption")
    func retryNotAvailableForNonRetryableInterruption() async {
        let model = ObsidianSyncModel(
            port: FakeObsidianPort(
                status: .interrupted(reason: "auth-failed", retryable: false)
            )
        )
        await model.loadStatus()
        #expect(model.isRetryAvailable == false)
    }

    @Test("isRetryAvailable is false for healthy idle")
    func retryNotAvailableForIdle() async {
        let model = ObsidianSyncModel(
            port: FakeObsidianPort(status: .idle(checkpoint: nil))
        )
        await model.loadStatus()
        #expect(model.isRetryAvailable == false)
    }

    @Test("isRetryAvailable is true for retryable failure")
    func retryAvailableForRetryableFailure() async {
        let model = ObsidianSyncModel(
            port: FakeObsidianPort(
                status: .failed(reason: "timeout", retryable: true)
            )
        )
        await model.loadStatus()
        #expect(model.isRetryAvailable == true)
    }

    @Test("isRetryAvailable is false for terminal failure")
    func retryNotAvailableForTerminalFailure() async {
        let model = ObsidianSyncModel(
            port: FakeObsidianPort(
                status: .failed(reason: "fatal", retryable: false)
            )
        )
        await model.loadStatus()
        #expect(model.isRetryAvailable == false)
    }

    @Test("retrySync records restarted outcome when daemon accepts")
    func retrySyncAccepted() async throws {
        let fake = FakeObsidianPort(
            status: .interrupted(reason: "network-lost", retryable: true),
            retryOutcome: .restarted
        )
        let model = ObsidianSyncModel(port: fake)

        await model.retrySync()

        #expect(model.lastRetryOutcome == .restarted)
        let log = await fake.callLog
        #expect(log.contains("retrySync"))
    }

    @Test("retrySync records refused outcome verbatim when daemon refuses")
    func retrySyncRefused() async throws {
        let fake = FakeObsidianPort(
            retryOutcome: .refused(reason: "not-retryable")
        )
        let model = ObsidianSyncModel(port: fake)

        await model.retrySync()

        let outcome = try #require(model.lastRetryOutcome)
        if case .refused(let r) = outcome {
            #expect(r == "not-retryable")
        } else {
            Issue.record("Expected .refused retry outcome, got \(outcome)")
        }
    }
}
