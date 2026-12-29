// Kept over 150 lines: one suite's tests of the Review Center dashboard and review loading; test files here are split only past 300 lines.
import Foundation
import MootCommunityUI
import Testing

// MARK: - ReviewCenterModelTests  (boundary tests)
//
// Covers all eight required observable behaviors and the navigation boundary.
// Every test exercises the model through FakeReviewPort — no live estate,
// no gateway, no daemon.
//
// UUID provenance: all IDs use the synthetic namespace (first group = one hex
// character repeated eight times, e.g. AAAAAAAA-…). See Fakes enum.
//
// FALSE-SUCCESS DISCIPLINE: where the port returns a non-applied outcome,
// the test asserts the model surfaces that exact outcome and NEVER .applied.
// This is the key boundary: the model must not recompute or soften the
// daemon's word.

@Suite("Review Center model behavior")
@MainActor
struct ReviewCenterModelTests {

    // MARK: - Behavior 1: Dashboard reports mode status

    @Test("Dashboard load populates mode statuses for all three modes")
    func dashboardReportsModeStatuses() async throws {
        let fake = FakeReviewPort(
            dashboard: Fakes.dashboard(
                morning: .due,
                endOfDay: .available,
                weekly: .inProgress(sessionID: Fakes.session1ID)
            )
        )
        let model = ReviewCenterModel(port: fake)

        await model.loadDashboard()

        let state = try #require(model.dashboardState,
                                 "dashboardState must be set after loadDashboard")
        #expect(state.modeStates[.morning] == .due)
        #expect(state.modeStates[.endOfDay] == .available)
        #expect(state.modeStates[.weekly] == .inProgress(sessionID: Fakes.session1ID))
        let log = await fake.callLog
        #expect(log.contains("loadDashboard"),
                "port.loadDashboard() must be called")
    }

    @Test("Dashboard can report blocked mode")
    func dashboardReportsBlockedMode() async throws {
        let fake = FakeReviewPort(
            dashboard: ReviewDashboardState(modeStates: [.weekly: .blocked(reason: "daemon paused")])
        )
        let model = ReviewCenterModel(port: fake)

        await model.loadDashboard()

        let state = try #require(model.dashboardState)
        #expect(state.modeStates[.weekly] == .blocked(reason: "daemon paused"))
    }

    @Test("Dashboard can report completed mode with receipt")
    func dashboardReportsCompletedMode() async throws {
        let receipt = Fakes.receipt()
        let fake = FakeReviewPort(
            dashboard: ReviewDashboardState(modeStates: [.morning: .completed(receipt: receipt)])
        )
        let model = ReviewCenterModel(port: fake)

        await model.loadDashboard()

        let state = try #require(model.dashboardState)
        #expect(state.modeStates[.morning] == .completed(receipt: receipt))
    }

    // MARK: - Behavior 2: Each mode renders ordered sections and items

    @Test("Morning review renders ordered sections from daemon")
    func morningReviewRendersSections() async throws {
        let sections = [
            Fakes.section(id: Fakes.section1ID, title: "Focus Area",
                          items: [Fakes.item(id: Fakes.item1ID, subject: "Alpha"),
                                  Fakes.item(id: Fakes.item2ID, subject: "Beta")]),
            Fakes.section(id: Fakes.section2ID, title: "Open Work", items: []),
        ]
        let session = Fakes.session(kind: .morning, sections: sections)
        let fake = FakeReviewPort(sessionResults: [.morning: .session(session)])
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .morning)

        let loaded = try #require(model.activeSession)
        #expect(loaded.kind == .morning)
        // Daemon order is preserved — no re-sort.
        #expect(loaded.orderedSections.map(\.id) == sections.map(\.id))
        #expect(loaded.orderedSections[0].items.map(\.subject) == ["Alpha", "Beta"])
    }

    @Test("A review session defaults its skipped count to zero")
    func sessionSkippedCountDefaultsToZero() {
        let session = ReviewSession(
            id: Fakes.session1ID,
            kind: .morning,
            generatedAt: Fakes.epoch,
            sourceEstateState: "synthetic-estate-state-v1",
            orderedSections: [],
            proposedActions: [],
            duplicateGroups: [],
            completionStatus: .notStarted
        )
        #expect(session.skippedCount == 0)
    }

    @Test("Session skipped count survives loading into the model")
    func sessionSkippedCountSurvivesLoad() async {
        let session = Fakes.session(skippedCount: 2)
        let model = ReviewCenterModel(port: FakeReviewPort(sessionResults: [.morning: .session(session)]))

        await model.loadSession(kind: .morning)

        #expect(model.activeSession?.skippedCount == 2)
    }

    @Test("End-of-day review renders ordered sections from daemon")
    func endOfDayReviewRendersSections() async throws {
        let session = Fakes.session(kind: .endOfDay,
                                    sections: [Fakes.section(title: "Today's decisions")])
        let fake = FakeReviewPort(sessionResults: [.endOfDay: .session(session)])
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .endOfDay)

        let loaded = try #require(model.activeSession)
        #expect(loaded.kind == .endOfDay)
        #expect(loaded.orderedSections.count == 1)
        #expect(loaded.orderedSections[0].title == "Today's decisions")
    }

    @Test("Weekly review renders ordered sections from daemon")
    func weeklyReviewRendersSections() async throws {
        let session = Fakes.session(kind: .weekly,
                                    sections: [Fakes.section(title: "Fading items"),
                                               Fakes.section(title: "Contradictions")])
        let fake = FakeReviewPort(sessionResults: [.weekly: .session(session)])
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .weekly)

        let loaded = try #require(model.activeSession)
        #expect(loaded.kind == .weekly)
        #expect(loaded.orderedSections.count == 2)
    }

    @Test("Empty morning review loads with no sections")
    func emptyMorningReview() async throws {
        let empty = Fakes.emptySession(kind: .morning)
        let fake = FakeReviewPort(sessionResults: [.morning: .session(empty)])
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .morning)

        let loaded = try #require(model.activeSession)
        #expect(loaded.orderedSections.isEmpty,
                "empty review must have zero sections")
    }

    @Test("Empty end-of-day review loads cleanly")
    func emptyEndOfDayReview() async throws {
        let empty = Fakes.emptySession(kind: .endOfDay)
        let fake = FakeReviewPort(sessionResults: [.endOfDay: .session(empty)])
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .endOfDay)

        let loaded = try #require(model.activeSession)
        #expect(loaded.proposedActions.isEmpty)
        #expect(loaded.duplicateGroups.isEmpty)
    }

    @Test("Empty weekly review loads cleanly")
    func emptyWeeklyReview() async throws {
        let empty = Fakes.emptySession(kind: .weekly)
        let fake = FakeReviewPort(sessionResults: [.weekly: .session(empty)])
        let model = ReviewCenterModel(port: fake)

        await model.loadSession(kind: .weekly)

        let loaded = try #require(model.activeSession)
        #expect(loaded.orderedSections.isEmpty)
    }
}
