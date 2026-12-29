import SwiftUI

#if os(macOS)
extension ObsidianSyncView {
    // MARK: - Sync status section (requirement 4: nine distinct states)

    @ViewBuilder
    var syncStatusSection: some View {
        GroupBox(label: Text(String(localized: "obsidian.section.status"))) {
            if model.isLoadingStatus {
                ProgressView()
                    .accessibilityLabel(String(localized: "obsidian.status.loading.a11y"))
            } else if let status = model.syncStatus {
                VStack(alignment: .leading, spacing: 4) {
                    syncStatusContent(status)
                    // Renders the last successful checkpoint regardless of current
                    // status (CONTRACT-05 losslessness). The .idle case shows it via
                    // its associated value above, so the footer is suppressed there.
                    if let cp = model.lastCheckpoint, !status.isIdle {
                        Text(
                            String(
                                localized:
                                    "obsidian.status.checkpoint \(cp.recordCount)"
                            )
                        )
                        .font(.caption)
                        .foregroundStyle(.secondary)
                        .accessibilityLabel(
                            String(
                                localized:
                                    "obsidian.status.checkpoint.a11y \(cp.recordCount)"
                            )
                        )
                    }
                }
            }
        }
    }
}
#endif
