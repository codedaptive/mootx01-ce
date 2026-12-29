import Foundation
import MootCommunityUI
import Testing

extension TransferModelTests {

    // MARK: - Plan / execute / cancel outcome surfacing

    // The views cannot be directly tested in this harness (no SwiftUI runtime).
    // These tests verify the model exposes outcome fields in the form the views
    // consume: the field is non-nil after a failure, and user-visible reason strings
    // are derivable (non-nil, non-empty).

    @Test("FIX 3: import plan failure exposed in lastImportPlanOutcome with reason")
    func importPlanFailureExposedForView() async throws {
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)
        await fake.setImportPlanOutcome(.failed(reason: "vault-locked"))

        await model.selectImportSource()
        await model.planImport()

        let outcome = try #require(model.lastImportPlanOutcome,
                                   "lastImportPlanOutcome must be set after a failed plan")
        if case .failed(let reason) = outcome {
            #expect(!reason.isEmpty, "plan failure reason must be non-empty for the view to surface")
            #expect(reason == "vault-locked")
        } else {
            Issue.record("Expected .failed import plan outcome, got \(outcome)")
        }
        // Plan must have been cleared on failure (stale-gate discipline).
        #expect(model.importPlan == nil,
                "importPlan must be nil after planning failure")
    }

    @Test("FIX 3: export plan failure exposed in lastExportPlanOutcome with reason")
    func exportPlanFailureExposedForView() async throws {
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)
        await fake.setExportPlanOutcome(.failed(reason: "permission-revoked"))

        await model.selectExportDestination()
        await model.selectExportScope()
        await model.planExport()

        let outcome = try #require(model.lastExportPlanOutcome)
        if case .failed(let reason) = outcome {
            #expect(!reason.isEmpty)
            #expect(reason == "permission-revoked")
        } else {
            Issue.record("Expected .failed export plan outcome, got \(outcome)")
        }
        #expect(model.exportPlan == nil)
    }

    @Test("FIX 3: import execute denial exposed in lastImportExecuteOutcome — the permission-loss-at-execute case")
    func importExecuteDenialExposedForView() async throws {
        // Permission-loss-at-execute case: the plan was permitted when planned, but the
        // daemon denies execution, and the denial must reach lastImportExecuteOutcome.
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)
        await fake.setImportExecutionOutcome(.denied(reason: "permission-revoked-at-execute"))

        await model.selectImportSource()
        await model.planImport()  // plan is permitted
        await model.executeImport()  // daemon denies at execute time

        let outcome = try #require(model.lastImportExecuteOutcome,
                                   "lastImportExecuteOutcome must be set after a denied execute")
        if case .denied(let reason) = outcome {
            #expect(!reason.isEmpty, "denial reason must be non-empty for the view to surface")
            #expect(reason == "permission-revoked-at-execute")
        } else {
            Issue.record("Expected .denied import execute outcome, got \(outcome)")
        }
        // No job ID must be produced — fail-closed.
        #expect(model.importJobID == nil,
                "importJobID must not be set after a denied execute")
    }

    @Test("FIX 3: import execute failure exposed in lastImportExecuteOutcome")
    func importExecuteFailureExposedForView() async throws {
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)
        await fake.setImportExecutionOutcome(.failed(reason: "system-error"))

        await model.selectImportSource()
        await model.planImport()
        await model.executeImport()

        let outcome = try #require(model.lastImportExecuteOutcome)
        if case .failed(let reason) = outcome {
            #expect(!reason.isEmpty)
            #expect(reason == "system-error")
        } else {
            Issue.record("Expected .failed import execute outcome, got \(outcome)")
        }
        #expect(model.importJobID == nil)
    }


    @Test("FIX 3: cancel failure exposed in lastCancelOutcome with reason")
    func cancelFailureExposedForView() async throws {
        // A failed cancel leaves job state unchanged, so the failure must reach lastCancelOutcome.
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)
        await fake.setCancelJobOutcome(.failed(reason: "cancel-request-failed"))

        await model.selectImportSource()
        await model.planImport()
        await model.executeImport()
        await model.cancelImportJob()

        let outcome = try #require(model.lastCancelOutcome,
                                   "lastCancelOutcome must be set after a failed cancel")
        if case .failed(let reason) = outcome {
            #expect(!reason.isEmpty, "cancel failure reason must be non-empty for the view to surface")
            #expect(reason == "cancel-request-failed")
        } else {
            Issue.record("Expected .failed cancel outcome, got \(outcome)")
        }
    }

    @Test("FIX 3: cancel notFound exposed in lastCancelOutcome")
    func cancelNotFoundExposedForView() async throws {
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)
        await fake.setCancelJobOutcome(.notFound)

        await model.selectImportSource()
        await model.planImport()
        await model.executeImport()
        await model.cancelImportJob()

        let outcome = try #require(model.lastCancelOutcome)
        #expect(outcome == .notFound,
                "lastCancelOutcome must be .notFound when the daemon reports the job unknown")
    }
}
