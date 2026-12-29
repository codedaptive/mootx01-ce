import SwiftUI

extension TransferView {

    /// An export the daemon refused because the chosen name is taken. The
    /// daemon's refusal writes and replaces nothing, so it reads as a
    /// refusal in secondary style, not as a red failure.
    func exportRefusalView(_ presented: CommunityDaemonReason) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(String(localized: "transfer.outcome.export.refused \(presented.explanation)"))
                .font(.caption)
                .foregroundStyle(.secondary)
                .accessibilityValue(presented.explanation)
            reasonCodeDetail(presented)
        }
    }
}
