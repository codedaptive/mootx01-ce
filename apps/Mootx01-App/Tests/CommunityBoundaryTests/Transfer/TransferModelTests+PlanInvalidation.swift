import Foundation
import MootCommunityUI
import Testing

extension TransferModelTests {

    // MARK: - Planning failure — stale plan cleared

    @Test("planning failure clears stale import plan so execution is blocked")
    func planningFailureClearsStalePlan() async {
        // If planning fails, any previously held plan must be cleared.
        // This prevents a stale permitted plan from gating a new failed attempt.
        let fake = FakeTransferPort(
            importPlanOutcome: .failed(reason: "daemon-unavailable")
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()

        #expect(model.importPlan == nil,
                "importPlan must be nil after planning fails — stale plan cleared")
        #expect(!model.canExecuteImport,
                "canExecuteImport must be false when no plan is held")

        // Confirm zero execute calls after failed planning.
        await model.executeImport()
        let log = await fake.callLog
        #expect(!log.contains("executeImport"),
                "executeImport must not be called when no plan is held after failure")
    }

    @Test("a new import source attempt invalidates the prior plan before cancellation")
    func importReselectionInvalidatesPlan() async {
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)
        await model.selectImportSource()
        await model.planImport()
        #expect(model.canExecuteImport)

        await fake.setImportSourceOutcome(.cancelled)
        await model.selectImportSource()
        #expect(model.importPlan == nil)
        #expect(!model.canExecuteImport)

        await model.executeImport()
        let log = await fake.callLog
        #expect(!log.contains("executeImport"))
    }

    @Test("a new export destination attempt invalidates the prior plan before cancellation")
    func exportDestinationReselectionInvalidatesPlan() async {
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)
        await model.selectExportDestination()
        await model.selectExportScope()
        await model.planExport()
        #expect(model.canExecuteExport)

        await fake.setExportDestinationOutcome(.cancelled)
        await model.selectExportDestination()
        #expect(model.exportPlan == nil)
        #expect(!model.canExecuteExport)

        await model.executeExport()
        let log = await fake.callLog
        #expect(!log.contains("executeExport"))
    }

    @Test("a new export scope attempt invalidates the prior plan before cancellation")
    func exportScopeReselectionInvalidatesPlan() async {
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)
        await model.selectExportDestination()
        await model.selectExportScope()
        await model.planExport()
        #expect(model.canExecuteExport)

        await fake.setExportScopeOutcome(.cancelled)
        await model.selectExportScope()
        #expect(model.exportPlan == nil)
        #expect(!model.canExecuteExport)

        await model.executeExport()
        let log = await fake.callLog
        #expect(!log.contains("executeExport"))
    }

    // MARK: - canExecuteImport / canExecuteExport guards (view-layer helpers)

    @Test("canExecuteImport is false at init and after refused plan")
    func canExecuteImportFalseWithoutPlan() async {
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)

        // At init: no plan → false.
        #expect(!model.canExecuteImport,
                "canExecuteImport must be false at model init (no plan)")

        // After refused plan: plan held but executionPermitted == false → false.
        await fake.setImportPlanOutcome(.planned(TransferFakes.refusedPlan()))
        await model.selectImportSource()
        await model.planImport()
        #expect(!model.canExecuteImport,
                "canExecuteImport must be false when plan.executionPermitted == false")
    }

    @Test("canExecuteImport is true only after daemon issues a permitted plan")
    func canExecuteImportTrueWithPermittedPlan() async {
        let fake = FakeTransferPort()
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()

        #expect(model.canExecuteImport,
                "canExecuteImport must be true when plan.executionPermitted == true")
    }
}
