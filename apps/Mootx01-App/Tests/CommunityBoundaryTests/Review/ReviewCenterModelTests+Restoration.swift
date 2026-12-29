// Kept over 150 lines: one suite's tests of Review Center session restoration and completion; test files here are split only past 300 lines.
import Foundation
import MootCommunityUI
import Testing

extension ReviewCenterModelTests {

    // MARK: - Behavior 7: Interrupted sessions / reconnect restoration

    @Test("Loading an in-progress session restores its canonical status")
    func reconnectRestoredCanonicalStatus() async throws {
        // Daemon returns the SAME session (same id, same inProgress status).
        let inProgressSession = Fakes.session(
            id: Fakes.session1ID,
            kind: .morning,
            status: .inProgress
        )
        let fake = FakeReviewPort(
            sessionResults: [.morning: .session(inProgressSession)]
        )
        let model = ReviewCenterModel(port: fake)

        // First load — simulates initial entry.
        await model.loadSession(kind: .morning)
        let first = try #require(model.activeSession)
        #expect(first.id == Fakes.session1ID)
        #expect(first.completionStatus == .inProgress)

        // Simulate leaving and returning.
        model.closeSession()
        #expect(model.activeSession == nil)

        // Second load — daemon returns the same session.
        await model.loadSession(kind: .morning)
        let reconnected = try #require(model.activeSession)

        // Stable identity: same session id after reconnect.
        #expect(reconnected.id == Fakes.session1ID,
                "reconnect must restore the same session id")
        // Canonical status is preserved from daemon, not re-derived.
        #expect(reconnected.completionStatus == .inProgress,
                "reconnect must restore canonical inProgress status")
    }

    @Test("Loading a previously completed session restores its completion receipt")
    func reconnectRestoredCompletionReceipt() async throws {
        let receipt = Fakes.receipt(summary: "Previously completed synthetic session")
        let completedSession = Fakes.session(
            id: Fakes.session1ID,
            kind: .endOfDay,
            status: .completed(receipt: receipt)
        )
        let fake = FakeReviewPort(
            sessionResults: [.endOfDay: .session(completedSession)]
        )
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .endOfDay)

        let loaded = try #require(model.activeSession)
        #expect(loaded.completionStatus == .completed(receipt: receipt),
                "daemon-reported completion must be restored on reconnect")
        #expect(model.completionReceipt?.summary == "Previously completed synthetic session",
                "completion receipt must be surfaced after reconnect")
    }

    @Test("Blocked session load surfaces block reason without a fallback session")
    func blockedSessionLoadSurfacesReason() async throws {
        let fake = FakeReviewPort(
            sessionResults: [.morning: .blocked(reason: "daemon maintenance window")]
        )
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .morning)

        #expect(model.activeSession == nil,
                "blocked session must not produce an activeSession")
        #expect(model.sessionBlockReason == "daemon maintenance window",
                "block reason must be surfaced accurately")
    }

    @Test("A reconnect refusal clears the previously visible session")
    func reconnectRefusalClearsStaleSession() async throws {
        let session = Fakes.session(kind: .morning, actions: [Fakes.action()])
        let fake = FakeReviewPort(sessionResults: [.morning: .session(session)])
        let model = ReviewCenterModel(port: fake)
        await model.loadSession(kind: .morning)
        model.selectAction(session.proposedActions[0])
        #expect(model.activeSession?.id == session.id)

        await fake.setSession(.blocked(reason: "session-no-longer-authoritative"), for: .morning)
        await model.loadSession(kind: .morning)

        #expect(model.activeSession == nil)
        #expect(model.pendingAction == nil)
        #expect(model.completionReceipt == nil)
        #expect(model.sessionBlockReason == "session-no-longer-authoritative")
    }

    // MARK: - Behavior 8: Completion records and displays receipt

    @Test("Completing a review records the daemon's receipt")
    func completingReviewRecordsReceipt() async throws {
        let receipt = Fakes.receipt(summary: "All synthetic items reviewed")
        let session = Fakes.session(status: .inProgress)
        let fake = FakeReviewPort(
            sessionResults: [.morning: .session(session)],
            completionResult: .completed(receipt: receipt)
        )
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .morning)
        await model.completeSession()

        let savedReceipt = try #require(model.completionReceipt,
                                        "completionReceipt must be set after complete")
        #expect(savedReceipt.summary == "All synthetic items reviewed")
        let log = await fake.callLog
        #expect(log.contains(where: { $0.hasPrefix("completeSession") }),
                "port.completeSession must be called")
    }

    @Test("Completion failure surfaces the error without setting a receipt")
    func completionFailureSurfacesError() async throws {
        let session = Fakes.session()
        let fake = FakeReviewPort(
            sessionResults: [.morning: .session(session)],
            completionResult: .failed("daemon rejected completion")
        )
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .morning)
        await model.completeSession()

        #expect(model.completionReceipt == nil,
                "failed completion must not produce a receipt")
        #expect(model.sessionBlockReason == "daemon rejected completion",
                "completion failure reason must be surfaced")
    }

    // MARK: - Completion failure surfacing inside sessionContent

    @Test("FIX 2: completion failure sets lastCompletionFailureReason while activeSession remains non-nil")
    func completionFailureSetsLastCompletionFailureReason() async throws {
        // The failure is held in lastCompletionFailureReason, which the view renders
        // inside sessionContent while activeSession stays non-nil.
        let session = Fakes.session(status: .inProgress)
        let fake = FakeReviewPort(
            sessionResults: [.morning: .session(session)],
            completionResult: .failed("daemon rejected completion")
        )
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .morning)
        await model.completeSession()

        // The dedicated field must be set.
        #expect(model.lastCompletionFailureReason == "daemon rejected completion",
                "lastCompletionFailureReason must carry the daemon's failure reason")
        // activeSession must still be non-nil — session is not cleared on completion failure.
        #expect(model.activeSession != nil,
                "activeSession must remain non-nil after completion failure")
        // No receipt must be produced — fail-closed.
        #expect(model.completionReceipt == nil,
                "no receipt must appear without daemon confirmation")
    }

    @Test("FIX 2: dismissCompletionFailure clears lastCompletionFailureReason")
    func dismissCompletionFailureClearsField() async throws {
        let session = Fakes.session(status: .inProgress)
        let fake = FakeReviewPort(
            sessionResults: [.morning: .session(session)],
            completionResult: .failed("dismiss-me")
        )
        let model = ReviewCenterModel(port: fake)
        await model.loadSession(kind: .morning)
        await model.completeSession()
        #expect(model.lastCompletionFailureReason == "dismiss-me")

        model.dismissCompletionFailure()

        #expect(model.lastCompletionFailureReason == nil,
                "dismissCompletionFailure() must clear lastCompletionFailureReason")
    }
}
