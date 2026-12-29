// Kept over 150 lines: one suite's tests of Review Center actions, reversals and duplicate groups; test files here are split only past 300 lines.
import Foundation
import MootCommunityUI
import Testing

extension ReviewCenterModelTests {

    // MARK: - Behavior 3: Actions explain effect before confirmation

    @Test("Selecting an action surfaces expectedEffect without applying")
    func selectingActionSurfacesEffect() async throws {
        let action = Fakes.action(effect: "Archive synthetic record")
        let session = Fakes.session(actions: [action])
        let fake = FakeReviewPort(sessionResults: [.morning: .session(session)])
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .morning)
        model.selectAction(action)

        // Effect is surfaced on pendingAction — view shows it before confirm.
        #expect(model.pendingAction?.id == action.id)
        #expect(model.pendingAction?.expectedEffect == "Archive synthetic record")
        // No call to port yet — selection is pure UI state.
        let log = await fake.callLog
        #expect(!log.contains(where: { $0.hasPrefix("applyAction") }),
                "selecting must not trigger port.applyAction")
        #expect(model.lastActionOutcome == nil,
                "outcome must be nil before any apply")
    }

    // MARK: - Behavior 4: Action outcomes without false success

    @Test("Applying an action reports applied outcome")
    func applyActionReportsApplied() async throws {
        let action = Fakes.action()
        let session = Fakes.session(actions: [action])
        let fake = FakeReviewPort(
            sessionResults: [.morning: .session(session)],
            actionOutcome: .applied
        )
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .morning)
        model.selectAction(action)
        await model.applyPendingAction()

        #expect(model.lastActionOutcome == .applied)
        let log = await fake.callLog
        #expect(log.contains(where: { $0.hasPrefix("applyAction") }))
    }

    @Test("Applying action in stale session reports staleSession — not applied")
    func applyActionInStaleSessionReportsStale() async throws {
        let action = Fakes.action()
        let session = Fakes.session(actions: [action])
        let fake = FakeReviewPort(
            sessionResults: [.morning: .session(session)],
            actionOutcome: .staleSession
        )
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .morning)
        model.selectAction(action)
        await model.applyPendingAction()

        // FALSE-SUCCESS BOUNDARY: staleSession must not appear as applied.
        #expect(model.lastActionOutcome == .staleSession,
                "staleSession port result must not be surfaced as applied")
        // Stale session means pending action is preserved for retry.
        #expect(model.pendingAction != nil,
                "pending action must survive a stale-session outcome for retry")
    }

    @Test("Successful apply clears pendingAction; non-success does not")
    func successClearsPendingActionNonSuccessDoesNot() async throws {
        let action = Fakes.action()
        let session = Fakes.session(actions: [action])

        // --- Applied: pendingAction must be cleared ---
        let successFake = FakeReviewPort(
            sessionResults: [.morning: .session(session)],
            actionOutcome: .applied
        )
        let successModel = ReviewCenterModel(port: successFake)
        await successModel.loadSession(kind: .morning)
        successModel.selectAction(action)
        await successModel.applyPendingAction()
        #expect(successModel.pendingAction == nil,
                "successful apply must clear pendingAction")

        // --- Conflict: pendingAction must be preserved ---
        let conflictFake = FakeReviewPort(
            sessionResults: [.morning: .session(session)],
            actionOutcome: .conflict("version mismatch")
        )
        let conflictModel = ReviewCenterModel(port: conflictFake)
        await conflictModel.loadSession(kind: .morning)
        conflictModel.selectAction(action)
        await conflictModel.applyPendingAction()
        #expect(conflictModel.pendingAction != nil,
                "conflict outcome must preserve pendingAction for correction")
    }

    // MARK: - Behavior 5: Reversible actions expose reversal

    @Test("Reversible action with reversalAvailable exposes reversal")
    func reversibleActionExposesReversal() async throws {
        let action = Fakes.action(isReversible: true, reversalAvailable: true)
        let session = Fakes.session(actions: [action])
        let fake = FakeReviewPort(sessionResults: [.morning: .session(session)])
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .morning)
        let loaded = try #require(model.activeSession)
        let loadedAction = try #require(loaded.proposedActions.first)

        #expect(loadedAction.isReversible == true)
        #expect(loadedAction.reversalAvailable == true,
                "daemon-reported reversalAvailable must be preserved")
    }

    @Test("Reversible action with reversalAvailable=false shows reversal as unavailable")
    func reversibleActionUnavailableReversal() async throws {
        let action = Fakes.action(isReversible: true, reversalAvailable: false)
        let session = Fakes.session(actions: [action])
        let fake = FakeReviewPort(sessionResults: [.morning: .session(session)])
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .morning)
        let loaded = try #require(model.activeSession)
        let loadedAction = try #require(loaded.proposedActions.first)

        #expect(loadedAction.isReversible == true,
                "isReversible comes from daemon and must be preserved")
        #expect(loadedAction.reversalAvailable == false,
                "daemon saying reversal is unavailable must be surfaced, not overridden")
    }

    @Test("Reversing an action forwards the call to the port and records outcome")
    func reversingActionRecordsOutcome() async throws {
        let action = Fakes.action(isReversible: true, reversalAvailable: true)
        let session = Fakes.session(actions: [action])
        let fake = FakeReviewPort(
            sessionResults: [.morning: .session(session)],
            actionOutcome: .applied  // reversal success also uses .applied
        )
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .morning)
        await model.reverseAction(action)

        #expect(model.lastActionOutcome == .applied)
        let log = await fake.callLog
        #expect(log.contains(where: { $0.hasPrefix("reverseAction") }),
                "port.reverseAction must be called")
    }

    // MARK: - Behavior 6: Duplicate groups

    @Test("Duplicate groups identify involved records and daemon-approved choices")
    func duplicateGroupsIdentifyRecords() async throws {
        let group = Fakes.duplicateGroup()
        let session = Fakes.session(groups: [group])
        let fake = FakeReviewPort(sessionResults: [.morning: .session(session)])
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .morning)

        let loaded = try #require(model.activeSession)
        let loadedGroup = try #require(loaded.duplicateGroups.first)
        #expect(loadedGroup.involvedRecordIDs.contains(Fakes.record1ID))
        #expect(loadedGroup.involvedRecordIDs.contains(Fakes.record2ID))
        // Daemon-approved choices are presented without modification.
        #expect(loadedGroup.resolutionChoices.count == 2)
        #expect(loadedGroup.resolutionChoices[0].id == Fakes.choice1ID)
        #expect(loadedGroup.resolutionChoices[1].id == Fakes.choice2ID)
    }

    @Test("Resolving a group submits daemon-approved choice and records outcome")
    func resolveDuplicateGroupSubmitsChoice() async throws {
        let group = Fakes.duplicateGroup()
        let session = Fakes.session(groups: [group])
        let fake = FakeReviewPort(
            sessionResults: [.morning: .session(session)],
            actionOutcome: .applied
        )
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .morning)
        await model.resolveGroup(groupID: group.id, choiceID: Fakes.choice1ID)

        #expect(model.lastActionOutcome == .applied)
        let log = await fake.callLog
        #expect(log.contains(where: { $0.hasPrefix("resolveGroup") }),
                "port.resolveGroup must be called with the daemon-approved choice")
    }

    /// A resolution that keeps a once-accepted record is
    /// partial. It is surfaced as partiallyApplied, never as applied, and the
    /// group counts as resolved, so the pending selection clears.
    @Test("Resolving a group that kept a once-accepted record surfaces partiallyApplied and clears the selection")
    func resolveGroupPartiallyAppliedOutcome() async throws {
        let group = Fakes.duplicateGroup()
        let session = Fakes.session(groups: [group])
        let fake = FakeReviewPort(
            sessionResults: [.morning: .session(session)],
            actionOutcome: .partiallyApplied(keptMemoryIDs: ["k1"], skippedCount: 2)
        )
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .morning)
        model.pendingGroupID = group.id
        model.pendingChoiceID = Fakes.choice1ID
        await model.resolveGroup(groupID: group.id, choiceID: Fakes.choice1ID)

        #expect(model.lastActionOutcome == .partiallyApplied(keptMemoryIDs: ["k1"], skippedCount: 2))
        #expect(model.pendingGroupID == nil && model.pendingChoiceID == nil)
    }

    @Test("Resolving a group with conflict outcome is surfaced accurately")
    func resolveGroupConflictOutcome() async throws {
        let group = Fakes.duplicateGroup()
        let session = Fakes.session(groups: [group])
        let fake = FakeReviewPort(
            sessionResults: [.morning: .session(session)],
            actionOutcome: .conflict("duplicate already resolved by another client")
        )
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .morning)
        await model.resolveGroup(groupID: group.id, choiceID: Fakes.choice1ID)

        // FALSE-SUCCESS BOUNDARY: conflict must not be surfaced as applied.
        #expect(model.lastActionOutcome == .conflict("duplicate already resolved by another client"))
    }
}
