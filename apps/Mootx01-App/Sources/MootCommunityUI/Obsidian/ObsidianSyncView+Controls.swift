import SwiftUI

#if os(macOS)
extension ObsidianSyncView {
    // MARK: - Controls section

    @ViewBuilder
    var controlsSection: some View {
        HStack(spacing: 12) {
            Button(String(localized: "obsidian.action.enable")) {
                Task { await model.enableSync() }
            }
            .accessibilityLabel(String(localized: "obsidian.action.enable.a11y"))
            .disabled(model.isOperationInFlight)

            Button(String(localized: "obsidian.action.disable")) {
                Task { await model.disableSync() }
            }
            .accessibilityLabel(String(localized: "obsidian.action.disable.a11y"))
            .disabled(model.isOperationInFlight)

            // Requirement 6: retry offered ONLY for retryable conditions.
            if model.isRetryAvailable {
                Button(String(localized: "obsidian.action.retry")) {
                    Task { await model.retrySync() }
                }
                .accessibilityLabel(String(localized: "obsidian.action.retry.a11y"))
                .accessibilityHint(String(localized: "obsidian.action.retry.hint"))
                .disabled(model.isOperationInFlight)
            }
        }

        // Enable outcome non-success surfacing: a daemon-refused Enable
        // (e.g. authorization missing, policy violation) gets inline feedback
        // so the user can distinguish it from a no-op. .enabled causes a
        // status reload that makes success visible; only .refused and
        // .failed need inline feedback here.
        if let outcome = model.lastEnableOutcome {
            switch outcome {
            case .enabled:
                EmptyView()  // Status section already reflects the new .starting state.
            case .refused(let reasonCode):
                let presented = CommunityDaemonReason(code: reasonCode)
                VStack(alignment: .leading, spacing: 2) {
                    Label(
                        String(localized: "obsidian.outcome.enable.refused \(presented.explanation)"),
                        systemImage: "hand.raised"
                    )
                    .font(.caption)
                    .foregroundStyle(.red)
                    .accessibilityLabel(
                        String(localized: "obsidian.outcome.enable.refused.a11y \(presented.explanation)")
                    )
                    .accessibilityValue(presented.explanation)
                    reasonCodeDetail(presented)
                }
            case .failed(let reasonCode):
                let presented = CommunityDaemonReason(code: reasonCode)
                VStack(alignment: .leading, spacing: 2) {
                    Text(String(localized: "obsidian.outcome.enable.failed \(presented.explanation)"))
                        .font(.caption)
                        .foregroundStyle(.red)
                        .accessibilityValue(presented.explanation)
                    reasonCodeDetail(presented)
                }
            }
        }

        // Retry outcome non-success surfacing: a refused or failed retry
        // gets inline feedback instead of looking like the button did
        // nothing. .restarted causes a status reload that makes success
        // visible in the status section; only .refused and .failed need
        // inline feedback.
        if let outcome = model.lastRetryOutcome {
            switch outcome {
            case .restarted:
                EmptyView()  // Status section shows new state after successful retry.
            case .refused(let reasonCode):
                let presented = CommunityDaemonReason(code: reasonCode)
                VStack(alignment: .leading, spacing: 2) {
                    Label(
                        String(localized: "obsidian.outcome.retry.refused \(presented.explanation)"),
                        systemImage: "hand.raised"
                    )
                    .font(.caption)
                    .foregroundStyle(.red)
                    .accessibilityLabel(
                        String(localized: "obsidian.outcome.retry.refused.a11y \(presented.explanation)")
                    )
                    .accessibilityValue(presented.explanation)
                    reasonCodeDetail(presented)
                }
            case .failed(let reasonCode):
                let presented = CommunityDaemonReason(code: reasonCode)
                VStack(alignment: .leading, spacing: 2) {
                    Text(String(localized: "obsidian.outcome.retry.failed \(presented.explanation)"))
                        .font(.caption)
                        .foregroundStyle(.red)
                        .accessibilityValue(presented.explanation)
                    reasonCodeDetail(presented)
                }
            }
        }

        // Disablement report — requirement 7: surface only what the daemon
        // reported. Never synthesize a "data removed" message from the status
        // transition alone.
        if let report = model.lastDisablementReport {
            switch report {
            case .disabledOnly:
                Text(String(localized: "obsidian.report.disabled.only"))
                    .font(.caption)
                    .foregroundStyle(.secondary)
            case .disabledAndRemoved:
                Text(String(localized: "obsidian.report.disabled.and.removed"))
                    .font(.caption)
                    .foregroundStyle(.secondary)
            case .failed(let reasonCode):
                let presented = CommunityDaemonReason(code: reasonCode)
                VStack(alignment: .leading, spacing: 2) {
                    Text(presented.explanation)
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
