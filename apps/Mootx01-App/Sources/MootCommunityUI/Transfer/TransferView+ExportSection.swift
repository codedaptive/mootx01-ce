import SwiftUI

#if os(macOS)
extension TransferView {

    // MARK: - Export section

    @ViewBuilder
    var exportSection: some View {
        VStack(alignment: .leading, spacing: 16) {
            exportDestinationGroup
            exportScopeGroup
            if model.exportPlan != nil {
                exportPlanGroup
            }
            exportJobGroup
            exportControlsGroup
        }
    }

    var exportDestinationGroup: some View {
        GroupBox(label: Text(String(localized: "transfer.export.destination.heading"))) {
            VStack(alignment: .leading, spacing: 8) {
                exportDestinationStatusRow
                Button(String(localized: "transfer.export.select.destination.button")) {
                    Task { await model.selectExportDestination() }
                }
                .disabled(model.isOperationInFlight)
                .accessibilityLabel(
                    String(localized: "transfer.export.select.destination.accessibility")
                )
            }
            .padding(.vertical, 4)
        }
    }

    @ViewBuilder
    var exportDestinationStatusRow: some View {
        switch model.exportDestinationOutcome {
        case .none:
            Text(String(localized: "transfer.export.destination.none"))
                .foregroundStyle(.secondary)
        case .selected(let url):
            Text(url.lastPathComponent)
        case .cancelled:
            Text(String(localized: "transfer.export.destination.cancelled"))
                .foregroundStyle(.secondary)
        case .denied(let reasonCode):
            let presented = CommunityDaemonReason(code: reasonCode)
            VStack(alignment: .leading, spacing: 2) {
                Text(String(localized: "transfer.export.destination.denied"))
                    .foregroundStyle(.red)
                    .accessibilityValue(presented.explanation)
                Text(presented.explanation)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                reasonCodeDetail(presented)
            }
        }
    }

    var exportScopeGroup: some View {
        GroupBox(label: Text(String(localized: "transfer.export.scope.heading"))) {
            VStack(alignment: .leading, spacing: 8) {
                exportScopeStatusRow
                Button(String(localized: "transfer.export.select.scope.button")) {
                    Task { await model.selectExportScope() }
                }
                .disabled(model.isOperationInFlight)
                .accessibilityLabel(
                    String(localized: "transfer.export.select.scope.accessibility")
                )
            }
            .padding(.vertical, 4)
        }
    }

    @ViewBuilder
    var exportScopeStatusRow: some View {
        switch model.exportScopeOutcome {
        case .none:
            Text(String(localized: "transfer.export.scope.none"))
                .foregroundStyle(.secondary)
        case .selected(_, let count, let description):
            VStack(alignment: .leading, spacing: 2) {
                Text(description)
                Text(String(localized: "transfer.export.scope.count \(count)"))
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        case .cancelled:
            Text(String(localized: "transfer.export.scope.cancelled"))
                .foregroundStyle(.secondary)
        }
    }

    var exportPlanGroup: some View {
        GroupBox(label: Text(String(localized: "transfer.export.plan.heading"))) {
            if let plan = model.exportPlan {
                planFieldsView(plan: plan, direction: .export)
                    .padding(.vertical, 4)
            }
        }
    }

    @ViewBuilder
    var exportJobGroup: some View {
        if model.exportJobID != nil {
            GroupBox(label: Text(String(localized: "transfer.export.job.heading"))) {
                VStack(alignment: .leading, spacing: 8) {
                    exportJobStateView
                    jobStatusRefreshOutcomeView(model.lastExportJobStatusOutcome)
                    Button(String(localized: "transfer.export.job.refresh.button")) {
                        Task { await model.refreshExportJobStatus() }
                    }
                    .disabled(model.isLoadingJobStatus)
                    .accessibilityLabel(
                        String(localized: "transfer.export.job.refresh.accessibility")
                    )
                }
                .padding(.vertical, 4)
            }
        }
    }
}
#endif
