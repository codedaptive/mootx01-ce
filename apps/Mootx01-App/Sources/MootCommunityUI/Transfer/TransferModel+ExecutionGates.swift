import Foundation

extension TransferModel {

    // MARK: - Derived helpers (view-layer convenience; no business logic)

    /// PLAN-BEFORE-MUTATION gate for import execution.
    ///
    /// True only when the model holds a daemon plan with executionPermitted == true.
    /// The view must disable the execute control when this is false.
    public var canExecuteImport: Bool {
        guard let plan = importPlan else { return false }
        return plan.executionPermitted
    }

    /// PLAN-BEFORE-MUTATION gate for export execution.
    public var canExecuteExport: Bool {
        guard let plan = exportPlan else { return false }
        return plan.executionPermitted
    }

    /// True only when the import job state is `.completed`.
    ///
    /// Requirement 8: partial failure, failed, and cancelled states must NOT
    /// produce true here. The model never collapses a non-complete state.
    public var isImportComplete: Bool {
        if case .completed = importJobState { return true }
        return false
    }

    /// True only when the export job state is `.completed`.
    public var isExportComplete: Bool {
        if case .completed = exportJobState { return true }
        return false
    }
}
