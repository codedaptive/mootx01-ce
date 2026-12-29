import SwiftUI

#if os(macOS)
extension TransferView {

    @ViewBuilder
    var importControlsGroup: some View {
        HStack(spacing: 12) {
            Button(String(localized: "transfer.import.plan.button")) {
                Task { await model.planImport() }
            }
            .disabled(model.isOperationInFlight || model.importSourceOutcome == nil)
            .accessibilityLabel(String(localized: "transfer.import.plan.button.accessibility"))
            .accessibilityHint(
                model.importSourceOutcome == nil
                ? String(localized: "transfer.import.plan.button.hint.no.source")
                : ""
            )

            Button(String(localized: "transfer.import.execute.button")) {
                Task { await model.executeImport() }
            }
            // PLAN-BEFORE-MUTATION: disabled whenever the model gate is false.
            // The view never evaluates executionPermitted itself.
            .disabled(model.isOperationInFlight || !model.canExecuteImport)
            .accessibilityLabel(String(localized: "transfer.import.execute.button.accessibility"))
            .accessibilityHint(
                !model.canExecuteImport
                ? String(localized: "transfer.import.execute.button.hint.no.plan")
                : ""
            )

            if model.importJobID != nil && !model.isImportComplete {
                Button(String(localized: "transfer.import.cancel.button")) {
                    Task { await model.cancelImportJob() }
                }
                .disabled(model.isOperationInFlight)
                .foregroundStyle(.red)
                .accessibilityLabel(
                    String(localized: "transfer.import.cancel.button.accessibility")
                )
            }
        }

        // Import plan failure surfacing. When planning fails the plan group
        // is hidden (importPlan is nil) so failure is otherwise invisible.
        if case .failed(let reasonCode) = model.lastImportPlanOutcome {
            let presented = CommunityDaemonReason(code: reasonCode)
            VStack(alignment: .leading, spacing: 2) {
                Text(String(localized: "transfer.outcome.import.plan.failed \(presented.explanation)"))
                    .font(.caption)
                    .foregroundStyle(.red)
                    .accessibilityValue(presented.explanation)
                reasonCodeDetail(presented)
            }
        }

        // Import execute outcome surfacing.
        // .submitted leads to a job ID and status display above; the user
        // sees it. .denied and .failed get inline feedback so the button
        // never looks like it did nothing. The permission-loss-at-execute
        // case (.denied) is especially critical to surface because the user
        // prepared a plan and expects a job to start.
        if let outcome = model.lastImportExecuteOutcome {
            switch outcome {
            case .submitted:
                EmptyView()  // Job section already shows the submitted state.
            case .denied(let reasonCode):
                let presented = CommunityDaemonReason(code: reasonCode)
                VStack(alignment: .leading, spacing: 2) {
                    Label(
                        String(localized: "transfer.outcome.import.execute.denied \(presented.explanation)"),
                        systemImage: "hand.raised"
                    )
                    .font(.caption)
                    .foregroundStyle(.red)
                    .accessibilityLabel(
                        String(localized: "transfer.outcome.import.execute.denied.a11y \(presented.explanation)")
                    )
                    .accessibilityValue(presented.explanation)
                    reasonCodeDetail(presented)
                }
            case .failed(let reasonCode):
                let presented = CommunityDaemonReason(code: reasonCode)
                VStack(alignment: .leading, spacing: 2) {
                    Text(String(localized: "transfer.outcome.import.execute.failed \(presented.explanation)"))
                        .font(.caption)
                        .foregroundStyle(.red)
                        .accessibilityValue(presented.explanation)
                    reasonCodeDetail(presented)
                }
            }
        }

        // Cancel outcome failure surfacing near the cancel button.
        // .cancelled advances importJobState to .cancelled(stage:) — already shown
        // in the job section. .alreadyComplete triggers a status reload — visible.
        // Only .failed and .notFound need inline feedback.
        if let outcome = model.lastCancelOutcome {
            switch outcome {
            case .cancelled, .alreadyComplete:
                EmptyView()
            case .notFound:
                Text(String(localized: "transfer.outcome.cancel.not.found"))
                    .font(.caption)
                    .foregroundStyle(.secondary)
            case .failed(let reasonCode):
                let presented = CommunityDaemonReason(code: reasonCode)
                VStack(alignment: .leading, spacing: 2) {
                    Text(String(localized: "transfer.outcome.cancel.failed \(presented.explanation)"))
                        .font(.caption)
                        .foregroundStyle(.red)
                        .accessibilityValue(presented.explanation)
                    reasonCodeDetail(presented)
                }
            }
        }
    }
}
#endif
