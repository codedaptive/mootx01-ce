import SwiftUI

#if os(macOS)
extension TransferView {

    // MARK: - Import section

    @ViewBuilder
    var importSection: some View {
        VStack(alignment: .leading, spacing: 16) {
            sourceSelectionGroup
            if model.importPlan != nil {
                importPlanGroup
            }
            importJobGroup
            importControlsGroup
        }
    }

    var sourceSelectionGroup: some View {
        GroupBox(label: Text(String(localized: "transfer.import.source.heading"))) {
            VStack(alignment: .leading, spacing: 8) {
                sourceStatusRow
                Button(String(localized: "transfer.import.select.source.button")) {
                    Task { await model.selectImportSource() }
                }
                .disabled(model.isOperationInFlight)
                .accessibilityLabel(String(localized: "transfer.import.select.source.accessibility"))
            }
            .padding(.vertical, 4)
        }
    }

    @ViewBuilder
    var sourceStatusRow: some View {
        switch model.importSourceOutcome {
        case .none:
            Text(String(localized: "transfer.import.source.none"))
                .foregroundStyle(.secondary)
                .accessibilityValue(String(localized: "transfer.import.source.none.value"))
        case .selected(let url, let format):
            VStack(alignment: .leading, spacing: 2) {
                // Filename only — no raw path exposed across the UI surface
                // (CONTRACT-08: no raw contents across the port boundary).
                Text(url.lastPathComponent)
                    .font(.body)
                Text(format.recognized
                     ? String(localized: "transfer.format.recognized \(format.name)")
                     : String(localized: "transfer.format.unrecognized \(format.name)"))
                    .font(.caption)
                    .foregroundStyle(format.recognized ? Color.primary : Color.red)
                    .accessibilityLabel(
                        format.recognized
                        ? String(localized: "transfer.format.recognized.accessibility \(format.name)")
                        : String(localized: "transfer.format.unrecognized.accessibility \(format.name)")
                    )
            }
        case .cancelled:
            Text(String(localized: "transfer.import.source.cancelled"))
                .foregroundStyle(.secondary)
        case .denied(let reasonCode):
            let presented = CommunityDaemonReason(code: reasonCode)
            VStack(alignment: .leading, spacing: 2) {
                Text(String(localized: "transfer.import.source.denied"))
                    .foregroundStyle(.red)
                    .accessibilityValue(presented.explanation)
                Text(presented.explanation)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                reasonCodeDetail(presented)
            }
        }
    }

    var importPlanGroup: some View {
        GroupBox(label: Text(String(localized: "transfer.import.plan.heading"))) {
            VStack(alignment: .leading, spacing: 8) {
                if let plan = model.importPlan {
                    planFieldsView(plan: plan, direction: .import)
                    Button(String(localized: "transfer.import.plan.refresh.button")) {
                        Task {
                            await model.selectImportSource()
                            await model.planImport()
                        }
                    }
                    .disabled(model.isOperationInFlight)
                    .accessibilityLabel(
                        String(localized: "transfer.import.plan.refresh.accessibility")
                    )
                }
            }
            .padding(.vertical, 4)
        }
    }

    @ViewBuilder
    var importJobGroup: some View {
        if model.importJobID != nil {
            GroupBox(label: Text(String(localized: "transfer.import.job.heading"))) {
                VStack(alignment: .leading, spacing: 8) {
                    importJobStateView
                    jobStatusRefreshOutcomeView(model.lastImportJobStatusOutcome)
                    Button(String(localized: "transfer.import.job.refresh.button")) {
                        Task { await model.refreshImportJobStatus() }
                    }
                    .disabled(model.isLoadingJobStatus)
                    .accessibilityLabel(
                        String(localized: "transfer.import.job.refresh.accessibility")
                    )
                }
                .padding(.vertical, 4)
            }
        }
    }
}
#endif
