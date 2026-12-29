import SwiftUI

#if os(macOS)
extension ObsidianSyncView {
    @ViewBuilder
    func syncStatusContent(_ status: ObsidianSyncStatus) -> some View {
        switch status {
        case .starting:
            ProgressView(String(localized: "obsidian.status.starting"))

        case .scanning:
            ProgressView(String(localized: "obsidian.status.scanning"))

        case .synchronizing(let progress):
            VStack(alignment: .leading, spacing: 4) {
                ProgressView(String(localized: "obsidian.status.synchronizing"))
                // Requirement 5: surface outstanding work when daemon supplies it.
                if let p = progress {
                    Text(
                        String(
                            localized:
                                "obsidian.status.progress \(p.pendingCount) \(p.totalCount)"
                        )
                    )
                    .font(.caption)
                    .foregroundStyle(.secondary)
                }
            }

        case .idle(let checkpoint):
            VStack(alignment: .leading, spacing: 4) {
                Label(
                    String(localized: "obsidian.status.idle"),
                    systemImage: "checkmark.circle"
                )
                // Requirement 5: surface last successful checkpoint when daemon
                // provides it.
                if let cp = checkpoint {
                    Text(
                        String(localized: "obsidian.status.checkpoint \(cp.recordCount)")
                    )
                    .font(.caption)
                    .foregroundStyle(.secondary)
                }
            }

        case .waiting(let until):
            VStack(alignment: .leading, spacing: 4) {
                Label(
                    String(localized: "obsidian.status.waiting"),
                    systemImage: "clock"
                )
                if let d = until {
                    Text(d, style: .relative)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
            }

        case .paused:
            Label(
                String(localized: "obsidian.status.paused"),
                systemImage: "pause.circle"
            )

        case .interrupted(let reasonCode, _):
            // Retry availability is shown via the controls section.
            let presented = CommunityDaemonReason(code: reasonCode)
            VStack(alignment: .leading, spacing: 4) {
                Label(
                    String(localized: "obsidian.status.interrupted"),
                    systemImage: "exclamationmark.triangle"
                )
                .foregroundStyle(.orange)
                Text(presented.explanation)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                reasonCodeDetail(presented)
            }
            .accessibilityElement(children: .combine)
            .accessibilityValue(presented.explanation)

        case .blocked(let reasonCode):
            // Requirement 8: blocked MUST be visually distinct from idle.
            // Uses red color and an explicit label to prevent any idle-state
            // misreading.
            let presented = CommunityDaemonReason(code: reasonCode)
            VStack(alignment: .leading, spacing: 4) {
                Label(
                    String(localized: "obsidian.status.blocked"),
                    systemImage: "xmark.circle"
                )
                .foregroundStyle(.red)
                Text(presented.explanation)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                reasonCodeDetail(presented)
            }
            .accessibilityElement(children: .combine)
            .accessibilityLabel(String(localized: "obsidian.status.blocked.a11y"))
            .accessibilityValue(presented.explanation)

        case .failed(let reasonCode, _):
            let presented = CommunityDaemonReason(code: reasonCode)
            VStack(alignment: .leading, spacing: 4) {
                Label(
                    String(localized: "obsidian.status.failed"),
                    systemImage: "exclamationmark.octagon"
                )
                .foregroundStyle(.red)
                Text(presented.explanation)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                reasonCodeDetail(presented)
            }
            .accessibilityElement(children: .combine)
            .accessibilityValue(presented.explanation)
        }
    }
}
#endif
