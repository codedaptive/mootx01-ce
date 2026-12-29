import SwiftUI

#if os(macOS)
extension LANControlView {
    // MARK: - Controls section

    @ViewBuilder
    var controlsSection: some View {
        HStack(spacing: 12) {
            // Start — requirement 8: all policy enforcement is the daemon's job.
            // This button submits a request; the model accepts or surfaces denial.
            Button(String(localized: "lan.action.start")) {
                Task { await model.startServing() }
            }
            .accessibilityLabel(String(localized: "lan.action.start.a11y"))
            .accessibilityHint(String(localized: "lan.action.start.hint"))
            .disabled(model.isOperationInFlight)

            // Stop — requirement 7: label says "stop", not "stopped", because
            // the button submits a request; the status section reflects confirmation.
            Button(String(localized: "lan.action.stop")) {
                Task { await model.stopServing() }
            }
            .accessibilityLabel(String(localized: "lan.action.stop.a11y"))
            .accessibilityHint(String(localized: "lan.action.stop.hint"))
            .disabled(model.isOperationInFlight)

            // Eligibility refresh — requirement 6.
            Button(String(localized: "lan.action.refresh.eligibility")) {
                Task { await model.refreshEligibility() }
            }
            .accessibilityLabel(
                String(localized: "lan.action.refresh.eligibility.a11y")
            )
            .disabled(model.isOperationInFlight)
        }

        // Start outcome surfacing. Active state is shown in the status section;
        // only non-success outcomes need inline feedback here.
        if let outcome = model.lastStartOutcome {
            switch outcome {
            case .started:
                EmptyView()  // Status section already shows .active.
            case .denied(let reasonCode):
                let presented = CommunityDaemonReason(code: reasonCode)
                VStack(alignment: .leading, spacing: 2) {
                    Label(
                        String(localized: "lan.outcome.denied \(presented.explanation)"),
                        systemImage: "hand.raised"
                    )
                    .font(.caption)
                    .foregroundStyle(.red)
                    reasonCodeDetail(presented)
                }
            case .failed(let reasonCode):
                let presented = CommunityDaemonReason(code: reasonCode)
                VStack(alignment: .leading, spacing: 2) {
                    Text(String(localized: "lan.outcome.failed \(presented.explanation)"))
                        .font(.caption)
                        .foregroundStyle(.red)
                    reasonCodeDetail(presented)
                }
            }
        }

        // Stop outcome failure surfacing. Confirmed stops are shown via
        // the status section; only failure feedback is shown inline.
        if let outcome = model.lastStopOutcome, case .failed(let reasonCode) = outcome {
            let presented = CommunityDaemonReason(code: reasonCode)
            VStack(alignment: .leading, spacing: 2) {
                Text(String(localized: "lan.outcome.stop.failed \(presented.explanation)"))
                    .font(.caption)
                    .foregroundStyle(.red)
                reasonCodeDetail(presented)
            }
        }

        // Eligibility refresh outcome surfacing. A refused or failed refresh leaves
        // the counts unchanged, so its reason is shown here. .updated is handled by
        // the policy section (counts change visibly there).
        if let outcome = model.lastEligibilityOutcome {
            switch outcome {
            case .updated:
                EmptyView()  // Policy section already shows updated counts.
            case .refused(let reasonCode):
                let presented = CommunityDaemonReason(code: reasonCode)
                VStack(alignment: .leading, spacing: 2) {
                    Label(
                        String(localized: "lan.outcome.eligibility.refused \(presented.explanation)"),
                        systemImage: "hand.raised"
                    )
                    .font(.caption)
                    .foregroundStyle(.red)
                    .accessibilityLabel(
                        String(localized: "lan.outcome.eligibility.refused.a11y \(presented.explanation)")
                    )
                    .accessibilityValue(presented.explanation)
                    reasonCodeDetail(presented)
                }
            case .failed(let reasonCode):
                let presented = CommunityDaemonReason(code: reasonCode)
                VStack(alignment: .leading, spacing: 2) {
                    Text(String(localized: "lan.outcome.eligibility.failed \(presented.explanation)"))
                        .font(.caption)
                        .foregroundStyle(.red)
                        .accessibilityValue(presented.explanation)
                    reasonCodeDetail(presented)
                }
            }
        }
    }
}
#endif
