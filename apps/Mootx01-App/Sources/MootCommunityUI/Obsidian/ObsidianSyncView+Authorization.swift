import SwiftUI

#if os(macOS)
extension ObsidianSyncView {
    // MARK: - Authorization section (requirement 2)

    @ViewBuilder
    var authorizationSection: some View {
        GroupBox(label: Text(String(localized: "obsidian.section.authorization"))) {
            VStack(alignment: .leading, spacing: 8) {
                if let authState = model.authorizationState {
                    switch authState {
                    case .valid(_, let name):
                        Label(
                            String(localized: "obsidian.auth.valid \(name)"),
                            systemImage: "checkmark.circle"
                        )
                        .accessibilityLabel(
                            String(localized: "obsidian.auth.valid.a11y \(name)")
                        )
                    case .missing:
                        Label(
                            String(localized: "obsidian.auth.missing"),
                            systemImage: "questionmark.circle"
                        )
                        .foregroundStyle(.secondary)
                    case .needsRenewal(_, let name, let reasonCode):
                        let presented = CommunityDaemonReason(code: reasonCode)
                        VStack(alignment: .leading, spacing: 4) {
                            Label(
                                String(localized: "obsidian.auth.needs.renewal \(name)"),
                                systemImage: "exclamationmark.triangle"
                            )
                            .foregroundStyle(.orange)
                            Text(presented.explanation)
                                .font(.caption)
                                .foregroundStyle(.secondary)
                            reasonCodeDetail(presented)
                        }
                        .accessibilityElement(children: .combine)
                    }
                }

                // Vault selection control — available for initial selection
                // and for replacement of an existing vault (requirement 1).
                Button(String(localized: "obsidian.action.select.vault")) {
                    Task { await model.selectVault() }
                }
                .accessibilityLabel(String(localized: "obsidian.action.select.vault.a11y"))
                .disabled(model.isOperationInFlight)

                // Surface vault selection denial with the humanized reason.
                // .selected is visible in the auth-state display above;
                // .cancelled is self-evident (picker dismissed without action).
                // Only .denied requires explicit inline feedback — the user
                // would otherwise see no indication that their selection was
                // refused by the daemon.
                if case .denied(let reasonCode) = model.lastVaultSelectionOutcome {
                    let presented = CommunityDaemonReason(code: reasonCode)
                    VStack(alignment: .leading, spacing: 2) {
                        Label(
                            String(localized: "obsidian.outcome.vault.denied \(presented.explanation)"),
                            systemImage: "hand.raised"
                        )
                        .font(.caption)
                        .foregroundStyle(.red)
                        .accessibilityLabel(
                            String(localized: "obsidian.outcome.vault.denied.a11y \(presented.explanation)")
                        )
                        .accessibilityValue(presented.explanation)
                        reasonCodeDetail(presented)
                    }
                }
            }
        }
    }
}
#endif
