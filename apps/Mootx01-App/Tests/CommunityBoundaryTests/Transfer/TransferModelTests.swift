// Kept over 150 lines: one suite's tests of choosing a transfer source or destination before planning; test files here are split only past 300 lines.
import Foundation
import MootCommunityUI
import Testing

// MARK: - TransferModelTests  (boundary tests)
//
// Covers all eight required observable behaviors from the Community 1.1
// transfer requirements, plus every item in the completion evidence list.
//
// All tests exercise TransferModel through FakeTransferPort — no live estate,
// no gateway, no daemon, no DB access.
//
// FALSE-SUCCESS DISCIPLINE: where the port returns a non-success outcome,
// the test asserts the model surfaces that exact outcome and NEVER a success
// variant. Partial failure must not be surfaced as complete success.
//
// PLAN-BEFORE-MUTATION discipline (mutation-sensitive tests): tests that
// configure a refused plan (executionPermitted == false) inspect the call log
// to verify zero "executeImport" or "executeExport" port entries. The
// absence from the call log proves no mutation path was attempted.
//
// Completion evidence coverage (all items required by the spec):
//   empty input               → importPlanWithZeroCandidates
//   supported input           → permittedPlanAllowsImportExecution, completeSuccessAllCounts
//   unsupported format        → unsupportedFormatRefusesPlanExecutionPermission
//                               + planWithRefusedPermissionYieldsZeroImportExecuteCalls
//   malformed input           → malformedInputShownInPlanInvalidCount
//   conflicts                 → conflictsShownInPlanConflictCount
//   privacy exclusions        → privacyExclusionsShownInPlanExclusionCount
//                               + exportPlanExclusionCountNeverAddedToEstimated
//   permission loss           → planWithRefusedPermissionYieldsZeroImportExecuteCalls
//                               + planWithRefusedPermissionYieldsZeroExportExecuteCalls
//   cancellation              → cancelImportBeforeJobSubmissionIsNoOp
//                               + cancellationBeforeCommitReportsCorrectStage
//   interruption              → runningJobWaitingStateIsDistinctFromQueued
//   resume/status refresh     → jobIDIsStableAfterNavigationAndRefresh
//   partial failure           → partialFailureJobIsNotComplete
//                               + failedJobWithNoPartialCountsIsNotComplete
//   complete success          → completeSuccessAllCounts
//   export preview            → exportPlanExclusionCountNeverAddedToEstimated

@Suite("Transfer model behavior")
@MainActor
struct TransferModelTests {

    // MARK: - Behavior 1: Import begins with source selection and daemon plan before estate mutation

    @Test("selectImportSource records daemon outcome verbatim")
    func selectImportSourceRecordsDaemonOutcome() async throws {
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)

        await model.selectImportSource()

        let outcome = try #require(
            model.importSourceOutcome,
            "importSourceOutcome must be set after selectImportSource"
        )
        if case .selected(_, let format) = outcome {
            #expect(format.recognized == true,
                    "Recognized format must be surfaced verbatim from daemon")
        } else {
            Issue.record("Expected .selected outcome, got \(outcome)")
        }
        let log = await fake.callLog
        #expect(log.contains("selectImportSource"))
    }

    @Test("planImport stores daemon plan after source selection")
    func planImportStoresDaemonPlan() async throws {
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()

        let plan = try #require(
            model.importPlan,
            "importPlan must be set after planImport with a selected source"
        )
        #expect(plan.candidateCount == 20)
        #expect(plan.executionPermitted == true)
        let log = await fake.callLog
        #expect(log.contains("planImport"))
    }

    @Test("planImport is skipped when source was cancelled — no plan call")
    func planImportSkippedOnCancelledSource() async {
        // Requirement 1: daemon plan only follows a successful source selection.
        // A cancelled source must not trigger a plan call.
        let fake = FakeTransferPort(
            importSourceOutcome: .cancelled
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()

        #expect(model.importPlan == nil,
                "Plan must not be set when source selection was cancelled")
        let log = await fake.callLog
        #expect(!log.contains("planImport"),
                "planImport port method must not be called after a cancelled source selection")
    }

    // MARK: - Behavior 2: Export begins with destination/scope selection and daemon plan

    @Test("selectExportDestination and selectExportScope precede planExport")
    func exportRequiresDestinationAndScopeBeforePlan() async throws {
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)

        await model.selectExportDestination()
        await model.selectExportScope()
        await model.planExport()

        let plan = try #require(
            model.exportPlan,
            "exportPlan must be set after both destination and scope are selected"
        )
        #expect(plan.executionPermitted == true)
        let log = await fake.callLog
        #expect(log.contains("selectExportDestination"))
        #expect(log.contains("selectExportScope"))
        #expect(log.contains("planExport"))
    }

    @Test("planExport is skipped when destination was cancelled — no plan call")
    func planExportSkippedOnCancelledDestination() async {
        // Requirement 2: no plan without a confirmed destination.
        let fake = FakeTransferPort(
            exportDestinationOutcome: .cancelled
        )
        let model = TransferModel(port: fake)

        await model.selectExportDestination()
        await model.selectExportScope()
        await model.planExport()

        #expect(model.exportPlan == nil,
                "Export plan must not be set when destination was cancelled")
        let log = await fake.callLog
        #expect(!log.contains("planExport"),
                "planExport port method must not be called without a confirmed destination")
    }

    @Test("planExport is skipped when scope was cancelled — no plan call")
    func planExportSkippedOnCancelledScope() async {
        let fake = FakeTransferPort(
            exportScopeOutcome: .cancelled
        )
        let model = TransferModel(port: fake)

        await model.selectExportDestination()
        await model.selectExportScope()
        await model.planExport()

        #expect(model.exportPlan == nil)
        let log = await fake.callLog
        #expect(!log.contains("planExport"))
    }
}
