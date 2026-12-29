import Foundation
import MootCommunityUI
import Testing

extension TransferModelTests {

    // MARK: - PLAN-BEFORE-MUTATION: mutation-sensitive tests
    // (a fake that refuses the plan must yield zero execute calls)

    @Test("plan with refused permission yields zero import execute calls")
    func planWithRefusedPermissionYieldsZeroImportExecuteCalls() async {
        // Completion evidence: permission loss + unsupported format
        // Mutation-sensitive: port.executeImport must never be called.
        let fake = FakeTransferPort(
            importPlanOutcome: .planned(TransferFakes.refusedPlan())
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()

        #expect(model.importPlan?.executionPermitted == false,
                "Model must hold the refused plan without promoting it")

        // Now attempt execution — model must not call the port.
        await model.executeImport()

        let log = await fake.callLog
        #expect(!log.contains("executeImport"),
                "executeImport port method must not be called when plan.executionPermitted == false")
        // The job ID must not be set — no mutation occurred.
        #expect(model.importJobID == nil,
                "No job ID must be set when plan refused execution permission")
    }

    @Test("plan with refused permission yields zero export execute calls")
    func planWithRefusedPermissionYieldsZeroExportExecuteCalls() async {
        // Mutation-sensitive: port.executeExport must never be called.
        let fake = FakeTransferPort(
            exportPlanOutcome: .planned(TransferFakes.refusedPlan())
        )
        let model = TransferModel(port: fake)

        await model.selectExportDestination()
        await model.selectExportScope()
        await model.planExport()

        await model.executeExport()

        let log = await fake.callLog
        #expect(!log.contains("executeExport"),
                "executeExport port method must not be called when plan.executionPermitted == false")
        #expect(model.exportJobID == nil)
    }

    @Test("no plan at all yields zero import execute calls")
    func noPlanYieldsZeroImportExecuteCalls() async {
        // Mutation-sensitive: no plan → no port execute call.
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)

        // Skip selectImportSource/planImport — execute with no held plan.
        await model.executeImport()

        let log = await fake.callLog
        #expect(!log.contains("executeImport"),
                "executeImport must not be called without a held plan")
        #expect(model.importJobID == nil)
    }

    @Test("permitted plan allows import execution and records job ID")
    func permittedPlanAllowsImportExecution() async throws {
        // Completion evidence: supported input
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()
        await model.executeImport()

        let jobID = try #require(
            model.importJobID,
            "importJobID must be set after daemon accepts the import job"
        )
        #expect(jobID == TransferFakes.primaryJobID,
                "Job ID must match daemon-issued ID verbatim (CONTRACT-08)")
        let log = await fake.callLog
        #expect(log.contains("executeImport"),
                "executeImport must be called when plan permits execution")
    }

    // MARK: - Behavior 4: User can cancel before execution without changing estate

    @Test("cancel import before job submission is a no-op — zero port cancel calls")
    func cancelImportBeforeJobSubmissionIsNoOp() async {
        // Requirement 4: cancellation before execution changes nothing.
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)

        // No job submitted — model has no importJobID.
        await model.cancelImportJob()

        let log = await fake.callLog
        #expect(!log.contains { $0.hasPrefix("cancelJob") },
                "cancelJob port method must not be called when no job has been submitted")
        // No last cancel outcome — the model did nothing.
        #expect(model.lastCancelOutcome == nil)
    }

    @Test("cancel export before job submission is a no-op")
    func cancelExportBeforeJobSubmissionIsNoOp() async {
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)

        await model.cancelExportJob()

        let log = await fake.callLog
        #expect(!log.contains { $0.hasPrefix("cancelJob") })
        #expect(model.lastCancelOutcome == nil)
    }
}
