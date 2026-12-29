// Kept over 150 lines: one suite's tests of running transfer jobs' progress and identity; test files here are split only past 300 lines.
import Foundation
import MootCommunityUI
import Testing

extension TransferModelTests {

    // MARK: - Behavior 5: Running jobs show truthful progress and survive reconnect

    @Test("running job shows daemon-supplied progress verbatim")
    func runningJobShowsDaemonProgress() async throws {
        let fake = FakeTransferPort(
            importExecutionOutcome: .submitted(jobID: TransferFakes.primaryJobID),
            jobStatusOutcome: .status(
                jobID: TransferFakes.primaryJobID,
                state: .running(progress: TransferProgress(processed: 7, total: 20))
            )
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()
        await model.executeImport()  // loads initial status

        if case .running(let progress) = model.importJobState {
            let p = try #require(progress, "Progress must be non-nil for a running job")
            #expect(p.processed == 7, "processed count must be daemon-supplied verbatim")
            #expect(p.total == 20, "total count must be daemon-supplied verbatim")
        } else {
            Issue.record("Expected .running state, got \(String(describing: model.importJobState))")
        }
    }

    @Test("job ID is stable after navigation and refresh — CONTRACT-08")
    func jobIDIsStableAfterNavigationAndRefresh() async throws {
        // Requirement 5: job identity survives navigation/reconnect.
        // The model must use the same stored job ID for the refresh call,
        // not synthesise a new one.
        let fake = FakeTransferPort(
            importExecutionOutcome: .submitted(jobID: TransferFakes.primaryJobID),
            jobStatusOutcome: .status(
                jobID: TransferFakes.primaryJobID,
                state: .running(progress: TransferProgress(processed: 12, total: 20))
            )
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()
        await model.executeImport()

        let initialJobID = try #require(model.importJobID)

        // Simulate navigation: refresh status using the same stable job ID.
        await model.refreshImportJobStatus()

        let refreshedJobID = try #require(model.importJobID)
        #expect(initialJobID == refreshedJobID,
                "Job ID must not change after refresh — CONTRACT-08 stable identity")

        let log = await fake.callLog
        // loadJobStatus called at least twice: once at submit, once at refresh.
        #expect(log.filter { $0.hasPrefix("loadJobStatus") }.count >= 2,
                "loadJobStatus must be called on refresh using the same stable ID")
    }

    @Test("failed import refresh exposes stale status instead of silently preserving authority")
    func failedImportRefreshIsSurfaced() async throws {
        let fake = FakeTransferPort(jobStatusOutcome: .status(
            jobID: TransferFakes.primaryJobID,
            state: .running(progress: TransferProgress(processed: 4, total: 10))
        ))
        let model = TransferModel(port: fake)
        await model.selectImportSource()
        await model.planImport()
        await model.executeImport()
        let lastConfirmed = model.importJobState

        await fake.setJobStatusOutcome(.failed(reason: "daemon-restarting"))
        await model.refreshImportJobStatus()

        #expect(model.importJobState == lastConfirmed)
        #expect(model.lastImportJobStatusOutcome == .failed(reason: "daemon-restarting"))
    }

    @Test("unknown export job is surfaced while preserving the last confirmed state")
    func unknownExportJobIsSurfaced() async throws {
        let fake = FakeTransferPort(
            exportExecutionOutcome: .submitted(jobID: TransferFakes.secondaryJobID),
            jobStatusOutcome: .status(
                jobID: TransferFakes.secondaryJobID,
                state: .queued
            )
        )
        let model = TransferModel(port: fake)
        await model.selectExportDestination()
        await model.selectExportScope()
        await model.planExport()
        await model.executeExport()

        await fake.setJobStatusOutcome(.notFound)
        await model.refreshExportJobStatus()

        #expect(model.exportJobState == .queued)
        #expect(model.lastExportJobStatusOutcome == .notFound)
    }

    @Test("mismatched job identity cannot replace confirmed progress")
    func mismatchedJobIdentityIsRefused() async throws {
        let fake = FakeTransferPort(jobStatusOutcome: .status(
            jobID: TransferFakes.primaryJobID,
            state: .running(progress: TransferProgress(processed: 2, total: 10))
        ))
        let model = TransferModel(port: fake)
        await model.selectImportSource()
        await model.planImport()
        await model.executeImport()
        let lastConfirmed = model.importJobState

        await fake.setJobStatusOutcome(.status(
            jobID: TransferFakes.secondaryJobID,
            state: .completed(counts: TransferFakes.successCounts(), receipt: "wrong-job")
        ))
        await model.refreshImportJobStatus()

        #expect(model.importJobState == lastConfirmed)
        #expect(model.lastImportJobStatusOutcome == .failed(reason: "job-identity-mismatch"))
    }

    @Test("waiting job state is surfaced as distinct from queued")
    func runningJobWaitingStateIsDistinctFromQueued() async throws {
        // Completion evidence: interruption (daemon-reported waiting state)
        let fake = FakeTransferPort(
            importExecutionOutcome: .submitted(jobID: TransferFakes.primaryJobID),
            jobStatusOutcome: .status(
                jobID: TransferFakes.primaryJobID,
                state: .waiting(reason: "rate-limit-backoff")
            )
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()
        await model.executeImport()

        if case .waiting(let reason) = model.importJobState {
            #expect(reason == "rate-limit-backoff",
                    "Waiting reason must be daemon-supplied verbatim")
        } else {
            Issue.record("Expected .waiting state, got \(String(describing: model.importJobState))")
        }
        // Structural guard: waiting != queued
        if case .queued = model.importJobState {
            Issue.record("Waiting state must not collapse to queued")
        }
    }
}
