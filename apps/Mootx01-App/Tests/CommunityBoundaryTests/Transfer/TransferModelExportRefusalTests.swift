import Foundation
@testable import MootCommunityUI
import Testing

@Suite("TransferModel export refusal")
@MainActor
struct TransferModelExportRefusalTests {
    nonisolated static let cases: [(phase: String, reason: String, expected: String?)] = [
        ("initial", "", nil),
        ("plan", "destination-exists", "destination-exists"),
        ("plan", "unexpected-failure", nil),
        ("execute-failed", "destination-exists", "destination-exists"),
        ("execute-failed", "unexpected-failure", nil),
        ("execute-denied", "destination-exists", "destination-exists"),
        ("execute-denied", "unexpected-failure", nil),
        ("job", "destination-exists", "destination-exists"),
        ("job", "unexpected-failure", nil),
    ]

    @Test("only a destination-exists export outcome is a refusal", arguments: cases)
    func exportRefusal(row: (phase: String, reason: String, expected: String?)) async {
        let plan: ExportPlanOutcome = row.phase == "plan"
            ? .failed(reason: row.reason) : .planned(TransferFakes.permittedPlan())
        let execution: ExportExecutionOutcome
        switch row.phase {
        case "execute-failed": execution = .failed(reason: row.reason)
        case "execute-denied": execution = .denied(reason: row.reason)
        default: execution = .submitted(jobID: TransferFakes.primaryJobID)
        }
        let state: TransferJobState = row.phase == "job"
            ? .failed(reason: row.reason, partial: nil) : .queued
        let model = TransferModel(port: FakeTransferPort(
            exportPlanOutcome: plan,
            exportExecutionOutcome: execution,
            jobStatusOutcome: .status(jobID: TransferFakes.primaryJobID, state: state)
        ))

        if row.phase != "initial" {
            await model.selectExportDestination()
            await model.selectExportScope()
            await model.planExport()
            if row.phase == "plan" {
                #expect(model.lastExportPlanOutcome == .failed(reason: row.reason))
                #expect(model.exportPlan == nil)
                #expect(!model.canExecuteExport)
            } else {
                await model.executeExport()
                #expect(model.lastExportExecuteOutcome == execution)
                if row.phase == "job" {
                    #expect(model.exportJobState == .failed(reason: row.reason, partial: nil))
                }
            }
        }
        #expect(model.exportRefusal?.code == row.expected)
    }
}
