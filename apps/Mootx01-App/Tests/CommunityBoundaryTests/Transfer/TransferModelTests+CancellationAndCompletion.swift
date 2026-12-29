// Kept over 150 lines: one suite's tests of transfer cancellation stages and completion counts; test files here are split only past 300 lines.
import Foundation
import MootCommunityUI
import Testing

extension TransferModelTests {

    // MARK: - Behavior 6: Cancellation reports stage

    @Test("cancellation before commit reports .beforeCommit stage")
    func cancellationBeforeCommitReportsCorrectStage() async throws {
        // Requirement 6: stage surfaced verbatim — no collapsing.
        // Completion evidence: cancellation (before any committed work)
        let fake = FakeTransferPort(
            importExecutionOutcome: .submitted(jobID: TransferFakes.primaryJobID),
            jobStatusOutcome: .status(
                jobID: TransferFakes.primaryJobID,
                state: .running(progress: nil)
            ),
            cancelJobOutcome: .cancelled(stage: .beforeCommit)
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()
        await model.executeImport()
        await model.cancelImportJob()

        if case .cancelled(let stage) = model.importJobState {
            #expect(stage == .beforeCommit,
                    "Cancel-before-commit must report .beforeCommit — no estate mutation")
        } else {
            Issue.record("Expected .cancelled state, got \(String(describing: model.importJobState))")
        }
    }

    @Test("cancellation during commit reports partial counts")
    func cancellationDuringCommitReportsPartialCounts() async throws {
        // Requirement 6: mid-commit cancellation reports daemon-supplied partial counts.
        let partial = TransferFakes.partialCounts(transferred: 6, failed: 2)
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

        if case .cancelled(let stage) = model.importJobState,
           case .duringCommit(let counts) = stage {
            #expect(counts.transferred == 6)
            #expect(counts.failed == 2)
        } else {
            Issue.record("Expected .cancelled(.duringCommit) state")
        }
    }

    @Test("cancellation after commit reports committed counts")
    func cancellationAfterCommitReportsCommittedCounts() async throws {
        // Requirement 6: post-commit cancellation reports what was committed.
        let committed = TransferCounts(
            transferred: 18, skipped: 1, conflicted: 0, excluded: 1, failed: 0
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

        if case .cancelled(let stage) = model.importJobState,
           case .afterCommit(let counts) = stage {
            #expect(counts.transferred == 18)
            #expect(counts.excluded == 1)
        } else {
            Issue.record("Expected .cancelled(.afterCommit) state")
        }
    }

    // MARK: - Behavior 7: Completion shows all counts + stable receipt

    @Test("complete success surfaces all five counts and receipt")
    func completeSuccessAllCounts() async throws {
        // Completion evidence: complete success
        let receipt = "receipt-aaaaaaaa-synthetic"
        let counts = TransferFakes.successCounts(transferred: 20)
        let fake = FakeTransferPort(
            importExecutionOutcome: .submitted(jobID: TransferFakes.primaryJobID),
            jobStatusOutcome: .status(
                jobID: TransferFakes.primaryJobID,
                state: .completed(counts: counts, receipt: receipt)
            )
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()
        await model.executeImport()

        if case .completed(let c, let r) = model.importJobState {
            #expect(c.transferred == 20, "transferred count must be daemon-supplied verbatim")
            #expect(c.skipped == 0)
            #expect(c.conflicted == 0)
            #expect(c.excluded == 0)
            #expect(c.failed == 0)
            #expect(r == receipt, "Receipt must be daemon-issued verbatim (CONTRACT-08)")
        } else {
            Issue.record("Expected .completed state, got \(String(describing: model.importJobState))")
        }
        // isImportComplete convenience flag
        #expect(model.isImportComplete,
                "isImportComplete must be true when job state is .completed")
    }

    @Test("completion with failed records surfaces all five count fields")
    func completionWithFailedRecordsSurfacesAllCounts() async throws {
        // Requirement 7: all five fields must be present even when some fail.
        let counts = TransferCounts(
            transferred: 14, skipped: 2, conflicted: 1, excluded: 3, failed: 5
        )
        let fake = FakeTransferPort(
            importExecutionOutcome: .submitted(jobID: TransferFakes.primaryJobID),
            jobStatusOutcome: .status(
                jobID: TransferFakes.primaryJobID,
                state: .completed(counts: counts, receipt: "receipt-bbbbbbbb")
            )
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()
        await model.executeImport()

        if case .completed(let c, _) = model.importJobState {
            #expect(c.transferred == 14)
            #expect(c.skipped == 2)
            #expect(c.conflicted == 1)
            #expect(c.excluded == 3)
            #expect(c.failed == 5)
        } else {
            Issue.record("Expected .completed state")
        }
    }
}
