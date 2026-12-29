import Foundation
import MootCommunityUI
import Testing

// Boundary tests for the workspace's Review session and Transfer job state
// across section switches. Section order and IDs are tested in
// WorkspaceSectionOrderTests.swift, section labels in WorkspaceAccessibilityTests.swift.
// Fakes come from the four feature test trees. All UUIDs below are synthetic.

@Suite("Operations workspace — state survival across section switches")
@MainActor
struct WorkspaceStateSurvivalTests {

    @Test("review in-progress session survives section switch")
    func reviewInProgressSurvivesSwitch() async {
        // Arrange: a review port that returns an in-progress session.
        let inProgressSessionID = UUID(uuidString: "AAAAAAAA-0099-4000-8000-000000000099")!
        let reviewPort = FakeReviewPort(
            dashboard: Fakes.dashboard(
                morning: .inProgress(sessionID: inProgressSessionID)
            ),
            sessionResults: [
                .morning: .session(
                    Fakes.session(
                        id: inProgressSessionID,
                        kind: .morning,
                        sections: [Fakes.section()],
                        status: .inProgress
                    )
                )
            ]
        )
        let model = CommunityOperationsWorkspaceModel(
            reviewPort: reviewPort,
            obsidianPort: FakeObsidianPort(),
            transferPort: FakeTransferPort(),
            lanPort: FakeLANPort()
        )

        // Act: load the review dashboard (drives session into in-progress).
        await model.reviewModel.loadDashboard()
        await model.reviewModel.loadSession(kind: .morning)

        // Capture the model identity before switching.
        let reviewModelBeforeSwitch = model.reviewModel
        let activeSessionBefore = model.reviewModel.activeSession

        // Switch to obsidian section and back.
        model.activeSection = "workspace.obsidian"
        model.activeSection = "workspace.review"

        // Assert: same model instance (no re-construction across switch).
        #expect(model.reviewModel === reviewModelBeforeSwitch,
                "reviewModel must be the same instance after section switch")

        // Assert: in-progress session state preserved.
        #expect(model.reviewModel.activeSession?.id == activeSessionBefore?.id,
                "active session ID must survive section switch")
        #expect(model.reviewModel.activeSession?.completionStatus == .inProgress,
                "session completion status must be .inProgress after switch")
    }

    @Test("transfer running job ID survives section switch")
    func transferRunningJobSurvivesSwitch() async {
        // Arrange: a transfer port that issues a running job.
        let primaryJobID = TransferFakes.primaryJobID
        let transferPort = FakeTransferPort(
            importSourceOutcome: TransferFakes.defaultImportSource(),
            importPlanOutcome: .planned(TransferFakes.permittedPlan()),
            importExecutionOutcome: .submitted(jobID: primaryJobID),
            jobStatusOutcome: .status(
                jobID: primaryJobID,
                state: .running(progress: TransferProgress(processed: 3, total: 10))
            )
        )
        let model = CommunityOperationsWorkspaceModel(
            reviewPort: FakeReviewPort(),
            obsidianPort: FakeObsidianPort(),
            transferPort: transferPort,
            lanPort: FakeLANPort()
        )

        // Act: drive transfer into a running-job state.
        await model.transferModel.selectImportSource()
        await model.transferModel.planImport()
        await model.transferModel.executeImport()
        await model.transferModel.refreshImportJobStatus()

        // Capture model identity and job state before switching.
        let transferModelBeforeSwitch = model.transferModel
        let jobIDBefore = model.transferModel.importJobID
        #expect(jobIDBefore != nil,
                "the submitted import must have produced a job ID before the switch")

        // Switch to review section and back.
        model.activeSection = "workspace.review"
        model.activeSection = "workspace.transfer"

        // Assert: same model instance (no re-construction across switch).
        #expect(model.transferModel === transferModelBeforeSwitch,
                "transferModel must be the same instance after section switch")

        // Assert: running job ID preserved (CONTRACT-08: same ID on reconnect).
        #expect(model.transferModel.importJobID == jobIDBefore,
                "import job ID must survive section switch — CONTRACT-08")
    }
}
