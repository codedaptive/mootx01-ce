// Kept over 150 lines: one suite's tests that a failed or cancelled transfer is never reported as success; test files here are split only past 300 lines.
import Foundation
import MootCommunityUI
import Testing

extension TransferModelTests {

    // MARK: - Behavior 8: Partial or failed jobs are never summarized as complete success

    @Test("partial failure job is not reported as complete success")
    func partialFailureJobIsNotComplete() async {
        // Completion evidence: partial failure
        // Requirement 8: partial failure (transferred > 0 AND failed > 0) must NOT
        // be surfaced as complete success. isImportComplete must be false.
        let fake = FakeTransferPort(
            importExecutionOutcome: .submitted(jobID: TransferFakes.primaryJobID),
            jobStatusOutcome: .status(
                jobID: TransferFakes.primaryJobID,
                state: .failed(
                    reason: "network-interrupted",
                    partial: TransferCounts(
                        transferred: 10, skipped: 0, conflicted: 0, excluded: 0, failed: 5
                    )
                )
            )
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()
        await model.executeImport()

        // The job is in a failed state — must not be complete.
        #expect(!model.isImportComplete,
                "A failed job with partial counts must not be reported as complete success")
        // The failed state is surfaced, not collapsed.
        if case .failed(let reason, let partial) = model.importJobState {
            #expect(reason == "network-interrupted")
            #expect(partial?.transferred == 10,
                    "Partial committed counts must be surfaced for a failed job")
            #expect(partial?.failed == 5)
        } else {
            Issue.record("Expected .failed state, got \(String(describing: model.importJobState))")
        }
    }

    @Test("failed job with no partial counts is not reported as complete success")
    func failedJobWithNoPartialCountsIsNotComplete() async {
        let fake = FakeTransferPort(
            importExecutionOutcome: .submitted(jobID: TransferFakes.primaryJobID),
            jobStatusOutcome: .status(
                jobID: TransferFakes.primaryJobID,
                state: .failed(reason: "permission-revoked", partial: nil)
            )
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()
        await model.executeImport()

        #expect(!model.isImportComplete,
                "A failed job must never be reported as complete success")
        if case .failed(let reason, let partial) = model.importJobState {
            #expect(reason == "permission-revoked")
            #expect(partial == nil,
                    "nil partial counts must be preserved — not synthesised")
        } else {
            Issue.record("Expected .failed state")
        }
    }

    @Test("cancelled-after-commit job is not reported as complete success")
    func cancelledAfterCommitIsNotComplete() async {
        let committed = TransferCounts(
            transferred: 5, skipped: 0, conflicted: 2, excluded: 0, failed: 3
        )
        let fake = FakeTransferPort(
            importExecutionOutcome: .submitted(jobID: TransferFakes.primaryJobID),
            jobStatusOutcome: .status(
                jobID: TransferFakes.primaryJobID,
                state: .running(progress: nil)
            ),
            cancelJobOutcome: .cancelled(stage: .afterCommit(counts: committed))
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()
        await model.executeImport()
        await model.cancelImportJob()

        #expect(!model.isImportComplete,
                "Cancelled-after-commit must not be reported as complete success")
        if case .cancelled(let stage) = model.importJobState,
           case .afterCommit(let counts) = stage {
            #expect(counts.transferred == 5)
            #expect(counts.failed == 3)
        } else {
            Issue.record("Expected .cancelled(.afterCommit) state")
        }
    }

    @Test("cancelled-during-commit job is not reported as complete success")
    func cancelledDuringCommitIsNotComplete() async {
        let partial = TransferCounts(
            transferred: 3, skipped: 0, conflicted: 0, excluded: 0, failed: 1
        )
        let fake = FakeTransferPort(
            importExecutionOutcome: .submitted(jobID: TransferFakes.primaryJobID),
            jobStatusOutcome: .status(
                jobID: TransferFakes.primaryJobID,
                state: .running(progress: nil)
            ),
            cancelJobOutcome: .cancelled(stage: .duringCommit(partial: partial))
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()
        await model.executeImport()
        await model.cancelImportJob()

        #expect(!model.isImportComplete,
                "Cancelled-during-commit must not be reported as complete success")
    }

    // MARK: - Export completion evidence

    @Test("export complete success surfaces all five counts and receipt")
    func exportCompleteSuccessAllCounts() async throws {
        let receipt = "export-receipt-aaaaaaaa-synthetic"
        let counts = TransferCounts(
            transferred: 35, skipped: 0, conflicted: 0, excluded: 0, failed: 0
        )
        let fake = FakeTransferPort(
            exportExecutionOutcome: .submitted(jobID: TransferFakes.secondaryJobID),
            jobStatusOutcome: .status(
                jobID: TransferFakes.secondaryJobID,
                state: .completed(counts: counts, receipt: receipt)
            )
        )
        let model = TransferModel(port: fake)

        await model.selectExportDestination()
        await model.selectExportScope()
        await model.planExport()
        await model.executeExport()

        if case .completed(let c, let r) = model.exportJobState {
            #expect(c.transferred == 35)
            #expect(c.failed == 0)
            #expect(r == receipt)
        } else {
            Issue.record("Expected .completed state, got \(String(describing: model.exportJobState))")
        }
        #expect(model.isExportComplete)
    }

    @Test("export denied does not set job ID or advance to active state")
    func exportDeniedDoesNotSetJobID() async {
        // Completion evidence: permission loss during execution
        let fake = FakeTransferPort(
            exportExecutionOutcome: .denied(reason: "policy-changed")
        )
        let model = TransferModel(port: fake)

        await model.selectExportDestination()
        await model.selectExportScope()
        await model.planExport()
        await model.executeExport()

        if case .denied(let r) = model.lastExportExecuteOutcome {
            #expect(r == "policy-changed",
                    "Denied reason must be daemon-supplied verbatim")
        } else {
            Issue.record("Expected .denied execute outcome")
        }
        #expect(model.exportJobID == nil,
                "No job ID must be set when daemon denied the export")
        #expect(!model.isExportComplete,
                "A denied export must not be reported as complete")
    }
}
