import SwiftUI

#if os(macOS)
extension LANControlView {
    // MARK: - Status section (requirement 4: six distinct states)

    @ViewBuilder
    var statusSection: some View {
        GroupBox(label: Text(String(localized: "lan.section.status"))) {
            if model.isLoadingStatus {
                ProgressView()
                    .accessibilityLabel(String(localized: "lan.status.loading.a11y"))
            } else {
                servingStatusContent(model.servingStatus)
            }
        }
    }

    @ViewBuilder
    private func servingStatusContent(_ status: LANServingStatus) -> some View {
        switch status {
        case .stopped:
            // Requirement 1: default-off state is clearly labeled.
            Label(
                String(localized: "lan.status.stopped"),
                systemImage: "wifi.slash"
            )
            .foregroundStyle(.secondary)

        case .starting:
            ProgressView(String(localized: "lan.status.starting"))

        case .active(let endpoint, let authState):
            // Requirement 3: surface the daemon-confirmed endpoint and auth state.
            VStack(alignment: .leading, spacing: 4) {
                Label(
                    String(localized: "lan.status.active"),
                    systemImage: "wifi"
                )
                Text(endpoint)
                    .font(.caption.monospaced())
                    .accessibilityLabel(String(localized: "lan.status.endpoint.a11y"))
                    .accessibilityValue(endpoint)
                // Requirement 8: auth state surfaced verbatim — expired is not hidden.
                switch authState {
                case .valid:
                    Text(String(localized: "lan.auth.valid"))
                        .font(.caption)
                        .foregroundStyle(.green)
                case .expired:
                    Text(String(localized: "lan.auth.expired"))
                        .font(.caption)
                        .foregroundStyle(.orange)
                case .notObtained:
                    Text(String(localized: "lan.auth.not.obtained"))
                        .font(.caption)
                        .foregroundStyle(.secondary)
                }
            }
            .accessibilityElement(children: .combine)

        case .interrupted(let reasonCode):
            let presented = CommunityDaemonReason(code: reasonCode)
            VStack(alignment: .leading, spacing: 4) {
                Label(
                    String(localized: "lan.status.interrupted"),
                    systemImage: "wifi.slash"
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
            // Blocked is structurally distinct from stopped — rendered in red
            // with an explicit blocked label so it cannot be read as idle.
            let presented = CommunityDaemonReason(code: reasonCode)
            VStack(alignment: .leading, spacing: 4) {
                Label(
                    String(localized: "lan.status.blocked"),
                    systemImage: "xmark.circle"
                )
                .foregroundStyle(.red)
                Text(presented.explanation)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                reasonCodeDetail(presented)
            }
            .accessibilityElement(children: .combine)
            .accessibilityLabel(String(localized: "lan.status.blocked.a11y"))
            .accessibilityValue(presented.explanation)

        case .failed(let reasonCode):
            let presented = CommunityDaemonReason(code: reasonCode)
            VStack(alignment: .leading, spacing: 4) {
                Label(
                    String(localized: "lan.status.failed"),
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
