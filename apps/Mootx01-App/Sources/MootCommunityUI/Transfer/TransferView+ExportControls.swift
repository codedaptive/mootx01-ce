import SwiftUI

#if os(macOS)
extension TransferView {

    @ViewBuilder
    var exportControlsGroup: some View {
        HStack(spacing: 12) {
            Button(String(localized: "transfer.export.plan.button")) {
                Task { await model.planExport() }
            }
            .disabled(
                model.isOperationInFlight
                || model.exportDestinationOutcome == nil
                || model.exportScopeOutcome == nil
            )
            .accessibilityLabel(String(localized: "transfer.export.plan.button.accessibility"))

            Button(String(localized: "transfer.export.execute.button")) {
                Task { await model.executeExport() }
            }
            // PLAN-BEFORE-MUTATION: disabled whenever model gate is false.
            .disabled(model.isOperationInFlight || !model.canExecuteExport)
            .accessibilityLabel(String(localized: "transfer.export.execute.button.accessibility"))
            .accessibilityHint(
                !model.canExecuteExport
                ? String(localized: "transfer.export.execute.button.hint.no.plan")
                : ""
            )

            if model.exportJobID != nil && !model.isExportComplete {
                Button(String(localized: "transfer.export.cancel.button")) {
                    Task { await model.cancelExportJob() }
                }
                .disabled(model.isOperationInFlight)
                .foregroundStyle(.red)
                .accessibilityLabel(
                    String(localized: "transfer.export.cancel.button.accessibility")
                )
            }
        }

        // Export plan failure surfacing. Mirrors the import pattern; a
        // destination-exists refusal shows as a refusal, not a red failure.
        if case .failed(let reasonCode) = model.lastExportPlanOutcome {
            let presented = CommunityDaemonReason(code: reasonCode)
            if model.exportRefusal?.code == reasonCode {
                exportRefusalView(presented)
            } else {
                VStack(alignment: .leading, spacing: 2) {
                    Text(String(localized: "transfer.outcome.export.plan.failed \(presented.explanation)"))
                        .font(.caption)
                        .foregroundStyle(.red)
                        .accessibilityValue(presented.explanation)
                    reasonCodeDetail(presented)
                }
            }
        }

        // Export execute outcome surfacing.
        // .denied is the permission-loss-at-execute case — invisible without this block.
        // A destination-exists .denied or .failed shows as a refusal.
        if let outcome = model.lastExportExecuteOutcome {
            switch outcome {
            case .submitted:
                EmptyView()  // Job section already shows the submitted state.
            case .denied(let reasonCode) where model.exportRefusal?.code == reasonCode,
                 .failed(let reasonCode) where model.exportRefusal?.code == reasonCode:
                exportRefusalView(CommunityDaemonReason(code: reasonCode))
            case .denied(let reasonCode):
                let presented = CommunityDaemonReason(code: reasonCode)
                VStack(alignment: .leading, spacing: 2) {
                    Label(
                        String(localized: "transfer.outcome.export.execute.denied \(presented.explanation)"),
                        systemImage: "hand.raised"
                    )
                    .font(.caption)
                    .foregroundStyle(.red)
                    .accessibilityLabel(
                        String(localized: "transfer.outcome.export.execute.denied.a11y \(presented.explanation)")
                    )
                    .accessibilityValue(presented.explanation)
                    reasonCodeDetail(presented)
                }
            case .failed(let reasonCode):
                let presented = CommunityDaemonReason(code: reasonCode)
                VStack(alignment: .leading, spacing: 2) {
                    Text(String(localized: "transfer.outcome.export.execute.failed \(presented.explanation)"))
                        .font(.caption)
                        .foregroundStyle(.red)
                        .accessibilityValue(presented.explanation)
                    reasonCodeDetail(presented)
                }
            }
        }

        // Cancel outcome failure surfacing (export side).
        // lastCancelOutcome is shared between import and export. The cancel button
        // is only visible while a job is running, so whichever job the cancel applied
        // to, its outcome is shown here if it's a failure.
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
