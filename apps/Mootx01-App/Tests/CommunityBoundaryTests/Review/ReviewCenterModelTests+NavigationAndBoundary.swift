import Foundation
import MootCommunityUI
import Testing

extension ReviewCenterModelTests {

    // MARK: - Navigation: all three modes reachable

    @Test("All three review modes can be independently loaded from the model")
    func allThreeModesReachableViaModel() async throws {
        let morningSession = Fakes.session(id: Fakes.session1ID, kind: .morning)
        let eodSession     = Fakes.session(id: Fakes.session2ID, kind: .endOfDay)
        let weeklySession  = Fakes.session(id: Fakes.session3ID, kind: .weekly)

        let fake = FakeReviewPort(sessionResults: [
            .morning: .session(morningSession),
            .endOfDay: .session(eodSession),
            .weekly: .session(weeklySession),
        ])
        let model = ReviewCenterModel(port: fake)

        // Each mode is independently navigable at the Review feature's own level.
        await model.loadSession(kind: .morning)
        #expect(model.activeSession?.kind == .morning,
                ".morning must be reachable")

        model.closeSession()
        await model.loadSession(kind: .endOfDay)
        #expect(model.activeSession?.kind == .endOfDay,
                ".endOfDay must be reachable")

        model.closeSession()
        await model.loadSession(kind: .weekly)
        #expect(model.activeSession?.kind == .weekly,
                ".weekly must be reachable")

        let log = await fake.callLog
        #expect(log.contains("loadSession(morning)"))
        #expect(log.contains("loadSession(endOfDay)"))
        #expect(log.contains("loadSession(weekly)"))
    }

    // MARK: - Boundary: model never derives an outcome the port did not supply

    @Test("Model forwards port outcome verbatim — never recomputes or softens it")
    func modelNeverDerivesOwnOutcome() async throws {
        // For each non-applied outcome, verify the model surfaces it exactly.
        let cases: [(ReviewActionOutcome, String)] = [
            (.alreadyApplied,             "alreadyApplied"),
            (.conflict("version clash"),   "conflict"),
            (.staleSession,               "staleSession"),
            (.refused("policy"),           "refused"),
            (.failed("io error"),          "failed"),
        ]

        for (outcome, label) in cases {
            let action = Fakes.action()
            let session = Fakes.session(actions: [action])
            let fake = FakeReviewPort(
                sessionResults: [.morning: .session(session)],
                actionOutcome: outcome
            )
            let model = ReviewCenterModel(port: fake)
            await model.loadSession(kind: .morning)
            model.selectAction(action)
            await model.applyPendingAction()

            #expect(model.lastActionOutcome == outcome,
                    "model must surface \(label) verbatim from port — not re-derive it")
        }
    }

    // MARK: - Populated review with all features

    @Test("Populated review loads sections, actions, and duplicate groups together")
    func populatedReviewLoadsAllFeatures() async throws {
        let action = Fakes.action(
            id: Fakes.action1ID,
            effect: "Promote synthetic memory to keystone",
            isReversible: true,
            reversalAvailable: true
        )
        let group = Fakes.duplicateGroup()
        let section = Fakes.section(
            items: [Fakes.item(subject: "Synthetic keystone candidate")]
        )
        let session = Fakes.session(
            kind: .weekly,
            sections: [section],
            actions: [action],
            groups: [group]
        )
        let fake = FakeReviewPort(sessionResults: [.weekly: .session(session)])
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .weekly)

        let loaded = try #require(model.activeSession)
        #expect(loaded.orderedSections.count == 1)
        #expect(loaded.proposedActions.count == 1)
        #expect(loaded.duplicateGroups.count == 1)
        #expect(loaded.proposedActions[0].expectedEffect == "Promote synthetic memory to keystone")
        #expect(loaded.duplicateGroups[0].involvedRecordIDs.count == 2)
    }
}
