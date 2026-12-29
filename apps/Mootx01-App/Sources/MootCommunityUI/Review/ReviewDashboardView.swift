// Kept over 150 lines: ReviewModeRowView is a private row used only by this dashboard, so it stays
// private beside the one view that uses it.

import SwiftUI

// MARK: - ReviewDashboardView

/// Dashboard: lists all three review modes with their daemon-reported status
/// and lets the user navigate into each mode's session view.
struct ReviewDashboardView: View {
    @Bindable var model: ReviewCenterModel

    var body: some View {
        Group {
            if model.isLoadingDashboard {
                ProgressView(String(localized: "Loading review dashboard…"))
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .accessibilityLabel(String(localized: "Loading review dashboard"))
            } else if let state = model.dashboardState {
                dashboardList(state: state)
            } else {
                ContentUnavailableView(
                    String(localized: "Review Center"),
                    systemImage: "checklist",
                    description: Text(String(localized: "Dashboard unavailable"))
                )
                .accessibilityLabel(String(localized: "Dashboard unavailable"))
            }
        }
        .navigationTitle(String(localized: "Reviews"))
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button(String(localized: "Refresh")) {
                    Task { await model.loadDashboard() }
                }
                .accessibilityLabel(String(localized: "Refresh review dashboard"))
            }
        }
    }

    @ViewBuilder
    private func dashboardList(state: ReviewDashboardState) -> some View {
        List {
            // Ordered by ReviewSessionKind.allCases — deterministic, no locale sort.
            ForEach(state.orderedModes, id: \.kind) { entry in
                ReviewModeRowView(
                    kind: entry.kind,
                    status: entry.status,
                    model: model
                )
            }
        }
        .accessibilityLabel(String(localized: "Review modes"))
    }
}

// MARK: - ReviewModeRowView

/// One row in the dashboard, showing the mode name, its status badge, and a
/// navigation link into the session view.
private struct ReviewModeRowView: View {
    let kind: ReviewSessionKind
    let status: ReviewModeStatus
    @Bindable var model: ReviewCenterModel

    var body: some View {
        NavigationLink(destination: sessionDestination) {
            HStack {
                VStack(alignment: .leading, spacing: 4) {
                    Text(kindLabel)
                        .font(.headline)
                        .accessibilityAddTraits(.isHeader)
                    Text(statusLabel)
                        .font(.subheadline)
                        .foregroundStyle(statusColor)
                    // Blocked modes show the exact reason code as a selectable
                    // detail under the human sentence (R-C14).
                    if let detail = ReviewModeStatusPresentation.blockedDetail(for: status) {
                        Text(detail)
                            .font(.caption2.monospaced())
                            .foregroundStyle(.secondary)
                            .textSelection(.enabled)
                    }
                }
                Spacer()
                statusBadge
            }
            .padding(.vertical, 4)
        }
        // Disable navigation for blocked modes — fail-closed: don't enter a
        // mode the daemon has blocked.
        .disabled(isBlocked)
        .accessibilityLabel(accessibilityLabel)
        .accessibilityValue(statusLabel)
        .accessibilityHint(isBlocked
            ? String(localized: "This review mode is unavailable")
            : String(localized: "Activate to open this review"))
    }

    // MARK: Computed strings — all through String(localized:)

    private var kindLabel: String {
        switch kind {
        case .morning:  String(localized: "Morning Review")
        case .endOfDay: String(localized: "End of Day Review")
        case .weekly:   String(localized: "Weekly Review")
        }
    }

    private var statusLabel: String {
        ReviewModeStatusPresentation.label(for: status)
    }

    private var statusColor: Color {
        switch status {
        case .available:   .secondary
        case .due:         .orange
        case .inProgress:  .blue
        case .completed:   .green
        case .blocked:     .red
        }
    }

    private var isBlocked: Bool {
        if case .blocked = status { return true }
        return false
    }

    private var accessibilityLabel: String {
        switch kind {
        case .morning:  String(localized: "Morning Review")
        case .endOfDay: String(localized: "End of Day Review")
        case .weekly:   String(localized: "Weekly Review")
        }
    }

    @ViewBuilder
    private var statusBadge: some View {
        switch status {
        case .due:
            Label(String(localized: "Due"), systemImage: "clock.badge.exclamationmark")
                .foregroundStyle(.orange)
                .font(.caption)
        case .completed:
            Label(String(localized: "Done"), systemImage: "checkmark.circle.fill")
                .foregroundStyle(.green)
                .font(.caption)
        case .inProgress:
            Label(String(localized: "Open"), systemImage: "clock.arrow.circlepath")
                .foregroundStyle(.blue)
                .font(.caption)
        default:
            EmptyView()
        }
    }

    @ViewBuilder
    private var sessionDestination: some View {
        ReviewSessionView(kind: kind, model: model)
    }
}
