import SwiftUI

#if os(macOS)
extension TransferView {

    @ViewBuilder
    func jobStatusRefreshOutcomeView(_ outcome: TransferJobStatusOutcome?) -> some View {
        switch outcome {
        case .status, .none:
            EmptyView()
        case .notFound:
            Text(String(localized: "transfer.outcome.job.status.not.found"))
                .font(.caption)
                .foregroundStyle(.orange)
        case .failed(let reasonCode):
            let presented = CommunityDaemonReason(code: reasonCode)
            VStack(alignment: .leading, spacing: 2) {
                Text(String(localized: "transfer.outcome.job.status.failed \(presented.explanation)"))
                    .font(.caption)
                    .foregroundStyle(.red)
                    .accessibilityValue(presented.explanation)
                reasonCodeDetail(presented)
            }
        }
    }

    /// Labeled technical detail ("Reason code: …") rendered under a human
    /// explanation. Selectable so a support request can carry the daemon's
    /// exact word; the code itself is never the primary display language.
    func reasonCodeDetail(_ presented: CommunityDaemonReason) -> some View {
        Text(presented.technicalDetail)
            .font(.caption2.monospaced())
            .foregroundStyle(.secondary)
            .textSelection(.enabled)
    }
}
#endif
