import SwiftUI

#if os(macOS)
extension TransferView {

    @ViewBuilder
    var importJobStateView: some View {
        switch model.importJobState {
        case .none:
            Text(String(localized: "transfer.job.state.loading"))
                .foregroundStyle(.secondary)
        case .queued:
            Text(String(localized: "transfer.job.state.queued"))
                .accessibilityValue(String(localized: "transfer.job.state.queued"))
        case .running(let progress):
            VStack(alignment: .leading, spacing: 4) {
                Text(String(localized: "transfer.job.state.running"))
                if let p = progress {
                    // Progress: daemon-supplied counts rendered verbatim.
                    Text(String(localized: "transfer.job.progress \(p.processed) \(p.total)"))
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .accessibilityLabel(
                            String(localized: "transfer.job.progress.accessibility \(p.processed) \(p.total)")
                        )
                }
            }
        case .waiting(let reasonCode):
            // Distinct from queued — requirement 5 (six states surfaced).
            let presented = CommunityDaemonReason(code: reasonCode)
            VStack(alignment: .leading, spacing: 2) {
                Text(String(localized: "transfer.job.state.waiting"))
                    .accessibilityValue(presented.explanation)
                Text(presented.explanation)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                reasonCodeDetail(presented)
            }
        case .completed(let counts, let receipt):
            // Requirement 7: all five count fields surfaced; receipt shown.
            countsView(counts: counts, receipt: receipt, complete: true)
        case .failed(let reasonCode, let partial):
            // Requirement 8: partial failure is never rendered as complete success.
            let presented = CommunityDaemonReason(code: reasonCode)
            VStack(alignment: .leading, spacing: 4) {
                Text(String(localized: "transfer.job.state.failed"))
                    .foregroundStyle(.red)
                    .accessibilityValue(presented.explanation)
                Text(presented.explanation)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                reasonCodeDetail(presented)
                if let counts = partial {
                    Text(String(localized: "transfer.job.state.failed.partial"))
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    countsView(counts: counts, receipt: nil, complete: false)
                }
            }
        case .cancelled(let stage):
            // Requirement 6: stage rendered verbatim — three distinct cases.
            cancellationStageView(stage: stage)
        }
    }

    @ViewBuilder
    var exportJobStateView: some View {
        switch model.exportJobState {
        case .none:
            Text(String(localized: "transfer.job.state.loading"))
                .foregroundStyle(.secondary)
        case .queued:
            Text(String(localized: "transfer.job.state.queued"))
        case .running(let progress):
            VStack(alignment: .leading, spacing: 4) {
                Text(String(localized: "transfer.job.state.running"))
                if let p = progress {
                    Text(String(localized: "transfer.job.progress \(p.processed) \(p.total)"))
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
            }
        case .waiting(let reasonCode):
            let presented = CommunityDaemonReason(code: reasonCode)
            VStack(alignment: .leading, spacing: 2) {
                Text(String(localized: "transfer.job.state.waiting"))
                    .accessibilityValue(presented.explanation)
                Text(presented.explanation)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                reasonCodeDetail(presented)
            }
        case .completed(let counts, let receipt):
            countsView(counts: counts, receipt: receipt, complete: true)
        case .failed(let reasonCode, let partial):
            let presented = CommunityDaemonReason(code: reasonCode)
            let refused = partial == nil && model.exportRefusal?.code == reasonCode
            VStack(alignment: .leading, spacing: 4) {
                Text(refused
                    ? String(localized: "transfer.job.state.refused")
                    : String(localized: "transfer.job.state.failed"))
                    .foregroundStyle(refused ? Color.secondary : Color.red)
                    .accessibilityValue(presented.explanation)
                Text(presented.explanation)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                reasonCodeDetail(presented)
                if let counts = partial {
                    countsView(counts: counts, receipt: nil, complete: false)
                }
            }
        case .cancelled(let stage):
            cancellationStageView(stage: stage)
        }
    }
}
#endif
