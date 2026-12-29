import SwiftUI

#if os(macOS)
extension LANControlView {
    // MARK: - Policy section (requirement 2, requirement 5)

    @ViewBuilder
    var policySection: some View {
        GroupBox(label: Text(String(localized: "lan.section.policy"))) {
            if let policy = model.servingPolicy {
                VStack(alignment: .leading, spacing: 4) {
                    // Requirement 2: show eligible count.
                    Text(String(localized: "lan.policy.eligible \(policy.eligibleCount)"))
                        .accessibilityLabel(
                            String(localized: "lan.policy.eligible.a11y \(policy.eligibleCount)")
                        )
                    // Requirement 5: ineligible count rendered as excluded,
                    // in a separate row — never merged with the eligible row.
                    if policy.ineligibleCount > 0 {
                        Text(
                            String(
                                localized:
                                    "lan.policy.excluded \(policy.ineligibleCount)"
                            )
                        )
                        .foregroundStyle(.secondary)
                        .accessibilityLabel(
                            String(
                                localized:
                                    "lan.policy.excluded.a11y \(policy.ineligibleCount)"
                            )
                        )
                    }
                    Text(policy.policyDescription)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    policyLoadFailure
                }
            } else if model.isLoadingPolicy || model.lastPolicyLoadOutcome == nil {
                ProgressView()
                    .accessibilityLabel(String(localized: "lan.policy.loading.a11y"))
            } else {
                policyLoadFailure
            }
        }
    }

    @ViewBuilder
    private var policyLoadFailure: some View {
        if let outcome = model.lastPolicyLoadOutcome {
            switch outcome {
            case .loaded:
                EmptyView()
            case .blocked(let reasonCode):
                let presented = CommunityDaemonReason(code: reasonCode)
                VStack(alignment: .leading, spacing: 2) {
                    Label(
                        String(localized: "lan.policy.blocked \(presented.explanation)"),
                        systemImage: "exclamationmark.triangle"
                    )
                    .font(.caption)
                    .foregroundStyle(.orange)
                    reasonCodeDetail(presented)
                }
                .accessibilityValue(presented.explanation)
            case .failed(let reasonCode):
                let presented = CommunityDaemonReason(code: reasonCode)
                VStack(alignment: .leading, spacing: 2) {
                    Label(
                        String(localized: "lan.policy.failed \(presented.explanation)"),
                        systemImage: "exclamationmark.octagon"
                    )
                    .font(.caption)
                    .foregroundStyle(.red)
                    reasonCodeDetail(presented)
                }
                .accessibilityValue(presented.explanation)
            }
        }
    }
}
#endif
